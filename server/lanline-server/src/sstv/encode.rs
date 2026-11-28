//! SSTV transmit: an image (RGB, at a [`Mode`]'s exact geometry) → the SSTV
//! audio waveform, and that audio → FM IQ for the SDR. The inverse of
//! `crate::sstv::demod`; the two are a matched pair (see the round-trip
//! tests). FM only — 2 m amateur SSTV, keyed like the voice `say` path.

use super::modes::{Color, Mode, ROBOT36_PORCH_SECS, ROBOT36_SEP_SECS};
use num_complex::Complex32;
use std::f64::consts::PI;

/// Audio sample rate the encoder emits (the TX chain's mic-audio rate).
pub const TX_AUDIO_RATE: f64 = 48_000.0;

/// Hard safety limit on one SSTV transmission, in seconds. It must exceed the
/// longest mode in [`crate::sstv::modes::MODES`] (Scottie DX, about 270 s);
/// a test enforces that.
pub const MAX_TX_SECS: f64 = 300.0;
const BLACK_HZ: f64 = 1500.0;
const WHITE_HZ: f64 = 2300.0;
const ROBOT36_PORCH_HZ: f64 = 1900.0;

struct Osc {
    phase: f64,
    out: Vec<f32>,
    /// Cumulative *intended* duration (s). Each `tone` extends `out` only to
    /// `round(target * RATE)` samples, so per-segment rounding never
    /// accumulates — the Nth line boundary stays within ½ sample of
    /// `N * mode.line`, which the decoder's sync tracker relies on.
    target: f64,
}
impl Osc {
    fn new(cap: usize) -> Self {
        Self { phase: 0.0, out: Vec::with_capacity(cap), target: 0.0 }
    }
    /// Append a constant `freq` tone spanning the next `secs`, phase-continuous.
    fn tone(&mut self, freq: f64, secs: f64) {
        self.target += secs;
        let want = (self.target * TX_AUDIO_RATE).round() as usize;
        let step = 2.0 * PI * freq / TX_AUDIO_RATE;
        while self.out.len() < want {
            self.out.push(self.phase.sin() as f32);
            self.phase += step;
            if self.phase > 1e6 {
                self.phase %= 2.0 * PI;
            }
        }
    }
    /// A row of pixels: one `mode.pixel`-long tone per level (0..1).
    fn scan(&mut self, levels: &[f64], pixel: f64) {
        for &l in levels {
            self.tone(BLACK_HZ + l.clamp(0.0, 1.0) * (WHITE_HZ - BLACK_HZ), pixel);
        }
    }
    /// The cumulative *intended* time position (drift-free), for line padding.
    fn secs(&self) -> f64 {
        self.target
    }
}

fn rgb_at(rgb: &[u8], i: usize) -> (f64, f64, f64) {
    let o = i * 3;
    (rgb[o] as f64 / 255.0, rgb[o + 1] as f64 / 255.0, rgb[o + 2] as f64 / 255.0)
}

/// JPEG full-range RGB→YCbCr, each returned as a 0..1 level (chroma centred
/// at 0.5) — the inverse of `demod::ycc_row`.
fn ycc_at(rgb: &[u8], i: usize) -> (f64, f64, f64) {
    let (r, g, b) = rgb_at(rgb, i);
    let y = 0.299 * r + 0.587 * g + 0.114 * b;
    let cb = -0.168736 * r - 0.331264 * g + 0.5 * b + 0.5;
    let cr = 0.5 * r - 0.418688 * g - 0.081312 * b + 0.5;
    (y.clamp(0.0, 1.0), cr.clamp(0.0, 1.0), cb.clamp(0.0, 1.0))
}

/// `rgb` must be exactly `mode.width * mode.height * 3` bytes.
pub fn encode(rgb: &[u8], mode: &Mode) -> Vec<f32> {
    let (w, h) = (mode.width, mode.height);
    assert_eq!(rgb.len(), w * h * 3, "encode: wrong pixel count for {}", mode.name);
    let mut o = Osc::new((mode.line * TX_AUDIO_RATE * h as f64) as usize + 48_000);

    // VIS header (matches demod::step_search / step_vis).
    o.tone(1900.0, 0.300);
    o.tone(1200.0, 0.010);
    o.tone(1900.0, 0.300);
    o.tone(1200.0, 0.030); // start bit
    let mut ones = 0u32;
    for i in 0..8 {
        let one = (mode.vis >> i) & 1 == 1;
        if one {
            ones += 1;
        }
        o.tone(if one { 1100.0 } else { 1300.0 }, 0.030);
    }
    o.tone(if ones % 2 == 1 { 1100.0 } else { 1300.0 }, 0.030); // even parity
    o.tone(1200.0, 0.030); // stop bit

    let line_secs = mode.line;
    match mode.color {
        Color::Rgb { order } => {
            // demod reads three components sync-to-sync as comps[0..3] and
            // maps R=comps[order[0]] … — so comps[order[c]] carries channel c.
            for y in 0..h {
                let base = y * w;
                let mut chan = [vec![0.0f64; w], vec![0.0; w], vec![0.0; w]];
                let [c0, c1, c2] = &mut chan;
                for (x, ((cr, cg), cb)) in
                    c0.iter_mut().zip(c1.iter_mut()).zip(c2.iter_mut()).enumerate()
                {
                    let (r, g, b) = rgb_at(rgb, base + x);
                    (*cr, *cg, *cb) = (r, g, b);
                }
                let start = o.secs();
                o.tone(1200.0, mode.sync);
                for c in 0..3 {
                    o.tone(BLACK_HZ, mode.sep);
                    let src = order.iter().position(|&s| s as usize == c).unwrap();
                    o.scan(&chan[src], mode.pixel);
                }
                pad_line(&mut o, start, line_secs);
            }
        }
        Color::Robot36 => {
            for y in 0..h {
                // A pair of rows shares its colour: R-Y goes out on the even
                // row and B-Y on the odd one, each averaged over both rows.
                let even = y % 2 == 0;
                let base = y * w;
                let partner = if even { (y + 1).min(h - 1) } else { y - 1 } * w;
                let mut yl = vec![0.0f64; w];
                let mut chroma = vec![0.0f64; w];
                for x in 0..w {
                    let (yy, cr, cb) = ycc_at(rgb, base + x);
                    let (_, other_cr, other_cb) = ycc_at(rgb, partner + x);
                    yl[x] = yy;
                    chroma[x] = if even { (cr + other_cr) / 2.0 } else { (cb + other_cb) / 2.0 };
                }
                let start = o.secs();
                o.tone(1200.0, mode.sync);
                o.tone(BLACK_HZ, mode.sep);
                o.scan(&yl, mode.pixel);
                o.tone(if even { BLACK_HZ } else { WHITE_HZ }, ROBOT36_SEP_SECS);
                o.tone(ROBOT36_PORCH_HZ, ROBOT36_PORCH_SECS);
                o.scan(&chroma, mode.pixel / 2.0);
                pad_line(&mut o, start, line_secs);
            }
        }
        Color::Pd => {
            // Two image rows per transmit line: Y-odd, R-Y, B-Y, Y-even.
            let mut y = 0;
            while y + 1 < h {
                let (b0, b1) = (y * w, (y + 1) * w);
                let mut yo = vec![0.0f64; w];
                let mut ye = vec![0.0f64; w];
                let mut ry = vec![0.0f64; w];
                let mut by = vec![0.0f64; w];
                for x in 0..w {
                    let (yy0, cr0, cb0) = ycc_at(rgb, b0 + x);
                    let (yy1, _, _) = ycc_at(rgb, b1 + x);
                    yo[x] = yy0;
                    ye[x] = yy1;
                    ry[x] = cr0;
                    by[x] = cb0;
                }
                let start = o.secs();
                o.tone(1200.0, mode.sync);
                o.tone(BLACK_HZ, mode.sep);
                o.scan(&yo, mode.pixel);
                o.scan(&ry, mode.pixel);
                o.scan(&by, mode.pixel);
                o.scan(&ye, mode.pixel);
                pad_line(&mut o, start, line_secs);
                y += 2;
            }
        }
    }
    o.out
}

fn pad_line(o: &mut Osc, line_start_secs: f64, line_secs: f64) {
    let remaining = line_secs - (o.secs() - line_start_secs);
    if remaining > 0.0 {
        o.tone(BLACK_HZ, remaining);
    }
}

/// FM-modulate a slab of 48 kHz audio onto IQ at `device_rate`, upsampling
/// linearly. `phase` accumulates across calls so consecutive chunks join
/// without a click.
pub fn fm_iq_chunk(
    audio: &[f32],
    device_rate: f64,
    deviation_hz: f64,
    phase: &mut f64,
) -> Vec<Complex32> {
    if audio.is_empty() {
        return Vec::new();
    }
    let up = device_rate / TX_AUDIO_RATE;
    let mut out = Vec::with_capacity((audio.len() as f64 * up) as usize + 4);
    let k = 2.0 * PI * deviation_hz / device_rate;
    let mut t = 0.0f64; // fractional position within the audio slab
    let last = audio.len() - 1;
    while (t as usize) <= last {
        let i = t as usize;
        let frac = (t - i as f64) as f32;
        let s = audio[i] + (audio[(i + 1).min(last)] - audio[i]) * frac;
        *phase += k * s as f64;
        out.push(Complex32::new(phase.cos() as f32, phase.sin() as f32));
        t += 1.0 / up;
    }
    if *phase > 1e6 {
        *phase %= 2.0 * PI;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sstv::demod::{Demod, Row, SstvDemod, SstvParams};
    use crate::sstv::modes::by_key;

    const DEV_RATE: f64 = 192_000.0;
    const DEV_HZ: f64 = 2_000.0;

    /// Build a `w×h` RGB test image: a horizontal R ramp, vertical G ramp,
    /// constant B.
    fn test_image(w: usize, h: usize) -> Vec<u8> {
        let mut v = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let o = (y * w + x) * 3;
                v[o] = ((x * 255) / w.max(1)) as u8;
                v[o + 1] = ((y * 255) / h.max(1)) as u8;
                v[o + 2] = 96;
            }
        }
        v
    }

    /// Run 48 kHz SSTV audio through FM and the decoder.
    fn decode(audio: &[f32], manual_mode: Option<&str>) -> Vec<Row> {
        // a little lead-in silence so the decoder's filters settle, and a
        // trailing tail so the final scan line is fully buffered
        let mut wav = vec![0.0f32; 4800];
        wav.extend_from_slice(audio);
        wav.extend(std::iter::repeat(0.0f32).take(9600));
        let mut phase = 0.0;
        let iq = fm_iq_chunk(&wav, DEV_RATE, DEV_HZ, &mut phase);
        let mut d = SstvDemod::new(
            DEV_RATE,
            &SstvParams {
                demod: Demod::Fm,
                deviation_hz: DEV_HZ,
                channel_bw_hz: 16_000.0,
                lo_offset_hz: 0.0,
                manual_mode: manual_mode.map(str::to_string),
                ..Default::default()
            },
        );
        let mut rows = Vec::new();
        for c in iq.chunks(16384) {
            rows.extend(d.feed(c));
        }
        rows
    }

    fn round_trip(mode_key: &str) -> (Vec<u8>, Vec<Row>, &'static Mode) {
        let mode = by_key(mode_key).unwrap();
        let img = test_image(mode.width, mode.height);
        let rows = decode(&encode(&img, mode), None);
        (img, rows, mode)
    }

    #[test]
    fn scottie1_round_trips() {
        let (img, rows, mode) = round_trip("scottie1");
        assert!(rows.len() >= mode.height - 2, "decoded {} of {} rows", rows.len(), mode.height);
        // spot-check a mid row against the source image: R ramps along x,
        // G is a constant vertical-ramp value, B is a constant.
        let ry = rows.iter().find(|r| r.y == mode.height / 2).expect("mid row");
        let (w, y) = (mode.width, mode.height / 2);
        let want = |x: usize, ch: usize| img[(y * w + x) * 3 + ch] as i32;
        for x in [w / 4, w / 2, (3 * w) / 4] {
            for (ch, &g) in ry.rgb[x].iter().enumerate() {
                assert!(
                    (g as i32 - want(x, ch)).abs() < 40,
                    "ch{ch}@{x}: {g} vs {}",
                    want(x, ch)
                );
            }
        }
    }

    /// Every channel of a few pixels in `row` must be close to the source.
    fn assert_row_matches(img: &[u8], row: &Row) {
        let w = row.width;
        for x in [w / 4, w / 2, (3 * w) / 4] {
            for (ch, &got) in row.rgb[x].iter().enumerate() {
                let want = img[(row.y * w + x) * 3 + ch] as i32;
                assert!((got as i32 - want).abs() < 40, "row {} ch{ch}@{x}: {got} vs {want}", row.y);
            }
        }
    }

    #[test]
    fn robot36_round_trips_in_colour() {
        let (img, rows, mode) = round_trip("robot36");
        assert_eq!(rows.len(), mode.height);
        assert!(rows.iter().enumerate().all(|(i, r)| r.y == i), "rows out of order");
        assert!(rows.last().unwrap().frame_done);
        assert_eq!(rows.iter().filter(|r| r.frame_done).count(), 1);
        for y in [2, 61, 120, 201, 237] {
            assert_row_matches(&img, &rows[y]);
        }
    }

    /// Frequency of a clean tone in `audio[from..to]` (seconds), from the
    /// identity x[n-1] + x[n+1] = 2 cos(w) x[n].
    fn tone_hz(audio: &[f32], from: f64, to: f64) -> f64 {
        let (a, b) = ((from * TX_AUDIO_RATE) as usize, (to * TX_AUDIO_RATE) as usize);
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for n in a + 1..b - 1 {
            let x = audio[n] as f64;
            num += x * (audio[n - 1] as f64 + audio[n + 1] as f64);
            den += 2.0 * x * x;
        }
        (num / den).clamp(-1.0, 1.0).acos() * TX_AUDIO_RATE / (2.0 * PI)
    }

    /// Checks the transmitted Robot 36 line against the specification's
    /// offsets, without involving our decoder.
    #[test]
    fn robot36_line_layout_matches_the_specification() {
        let mode = by_key("robot36").unwrap();
        // Pure red: Y = 0.299, R-Y at maximum, B-Y = 0.331.
        let red: Vec<u8> = [255u8, 0, 0].repeat(mode.width * mode.height);
        let audio = encode(&red, mode);
        let level = |l: f64| BLACK_HZ + l * (WHITE_HZ - BLACK_HZ);
        for line in [0usize, 1, 100, 101] {
            let start = crate::sstv::modes::VIS_SECS + line as f64 * 0.150;
            let even = line % 2 == 0;
            // (from ms, to ms, expected Hz)
            for (from, to, want) in [
                (1.0, 8.0, 1200.0),
                (9.5, 11.5, 1500.0),
                (13.0, 99.0, level(0.299)),
                (100.5, 104.0, if even { 1500.0 } else { 2300.0 }),
                (104.8, 105.8, 1900.0),
                (107.0, 149.0, level(if even { 1.0 } else { 0.331 })),
            ] {
                let got = tone_hz(&audio, start + from / 1000.0, start + to / 1000.0);
                assert!((got - want).abs() < 25.0, "line {line} at {from} ms: {got:.0} Hz, want {want:.0}");
            }
        }
    }

    /// Joining part-way through (forced mode, no VIS) on an odd line: the
    /// separator tone must still tell the two colours apart.
    #[test]
    fn robot36_joined_on_an_odd_line_keeps_its_colours() {
        let mode = by_key("robot36").unwrap();
        let img = test_image(mode.width, mode.height);
        let audio = encode(&img, mode);
        // from just before line 1's sync, for sixty lines
        let at = |secs: f64| (secs * TX_AUDIO_RATE) as usize;
        let first = crate::sstv::modes::VIS_SECS + mode.line;
        let part = &audio[at(first - 0.02)..at(first + 60.0 * mode.line)];
        let rows = decode(part, Some("robot36"));
        assert!(rows.len() > 50, "decoded {} rows", rows.len());
        // decoded row n is source row n + 1; skip row 0, which has no R-Y yet
        for n in [10usize, 31, 48] {
            let mut row = rows[n].clone();
            row.y = n + 1;
            assert_row_matches(&img, &row);
        }
    }

    #[test]
    fn pd120_round_trips_in_colour() {
        let (img, rows, mode) = round_trip("pd120");
        assert_eq!(rows.len(), mode.height);
        assert!(rows.last().unwrap().frame_done);
        for y in [2, 100, 250, 493] {
            assert_row_matches(&img, &rows[y]);
        }
    }

    #[test]
    fn vis_header_bits() {
        // Scottie 1 = VIS 60 = 0b0011_1100, even parity (4 ones → parity 0).
        let mode = by_key("scottie1").unwrap();
        let audio = encode(&test_image(mode.width, mode.height), mode);
        let ms = TX_AUDIO_RATE / 1000.0;
        // leader 300 + break 10 + leader 300 + start 30 = 640 ms in; bits are
        // 30 ms each, sampled at their centre.
        let bit0 = 640.0 * ms;
        // frequency of the bit's middle 20 ms via total zero-crossings / 2.
        let freq = |c: f64| {
            let (a, b) = ((c - 10.0 * ms) as usize, (c + 10.0 * ms) as usize);
            let zc = audio[a..b].windows(2).filter(|w| w[0].signum() != w[1].signum()).count();
            zc as f64 / 2.0 * TX_AUDIO_RATE / (b - a) as f64
        };
        for i in 0..8 {
            let f = freq(bit0 + (i as f64 + 0.5) * 30.0 * ms);
            let one = (mode.vis >> i) & 1 == 1;
            let target = if one { 1100.0 } else { 1300.0 };
            assert!((f - target).abs() < 60.0, "vis bit {i}: {f:.0} Hz, want {target}");
        }
    }

    #[test]
    fn every_mode_fits_the_tx_cap_and_matches_its_stated_duration() {
        for mode in crate::sstv::modes::MODES {
            let rgb = vec![0u8; mode.width * mode.height * 3];
            let secs = encode(&rgb, mode).len() as f64 / TX_AUDIO_RATE;
            assert!(secs < MAX_TX_SECS, "{}: {secs:.1} s exceeds the cap", mode.name);
            let stated = mode.duration_secs();
            assert!(
                (secs - stated).abs() < 0.5,
                "{}: encodes to {secs:.2} s but duration_secs() says {stated:.2} s",
                mode.name
            );
        }
    }
}
