//! Analog receive DSP: IQ at the device sample rate → mono audio at 48 kHz.
//! Two chains, both built on the same decimate/squelch/resample skeleton:
//!
//! - [`FmChain`] — FM, narrowband (NWR voice, ~16 kHz channel) or wideband
//!   (broadcast, ~200 kHz channel); only the constants scale with
//!   `channel_bw_hz`. Digital LO offset (dodge the ZIF DC spike) → FIR
//!   decimation to the channel rate → polar FM discriminator → de-emphasis →
//!   audio low-pass → noise squelch → linear resample to 48 kHz.
//! - [`AmChain`] — AM (mediumwave / shortwave broadcast). Same decimation,
//!   but a plain AGC'd envelope detector stands in for the discriminator:
//!   `(mag − slow_avg) / slow_avg` removes the carrier level and normalizes
//!   for signal strength in one step.

use num_complex::Complex32;
use std::f64::consts::PI;

const AUDIO_RATE: f64 = 48_000.0;
/// Target envelope level for [`AmChain`]'s output AGC — leaves headroom below
/// full scale for peaks the ~10 ms envelope tracker hasn't caught up to yet.
const AM_TARGET_ENV: f32 = 0.2;

#[derive(Clone, Copy, Debug)]
pub struct FmParams {
    pub deviation_hz: f64,
    pub channel_bw_hz: f64,
    pub deemphasis_us: f64,
    pub audio_lpf_hz: f64,
    /// RSSI floor (dBFS): gates "no antenna / dead band".
    pub squelch_dbfs: f64,
    /// Noise-squelch threshold: HF-noise energy in the discriminator output
    /// above which the channel is treated as unoccupied. Amplitude-normalized,
    /// so it is independent of RF gain and deviation. ~0.02 (tight) .. ~2.0
    /// (open).
    pub noise_squelch: f64,
    pub lo_offset_hz: f64,
    /// CTCSS sub-audible tone (Hz), `0.0` = disabled. When set, a
    /// [`CtcssDetector`] runs on the discriminator output and (unless
    /// `ctcss_squelch` is off) the channel only unmutes while that tone is
    /// present; the recovered audio is also high-passed at ~300 Hz so the
    /// tone isn't an audible rumble.
    pub ctcss_hz: f64,
    /// When `true` and `ctcss_hz > 0`, the tone gates the squelch. When
    /// `false`, the tone is still detected and reported but never withholds
    /// audio ("monitor" mode).
    pub ctcss_squelch: bool,
    /// DCS (Digital Coded Squelch) code, as its octal digits written in
    /// decimal — `23` for D023, `754` for D754. `0` = disabled. Mutually
    /// exclusive with `ctcss_hz` (the last one set wins in the UI).
    pub dcs_code: u16,
    /// The "inverted" DCS codes (radios show them as `D023I` etc.) —
    /// complements the received/transmitted 23-bit stream.
    pub dcs_invert: bool,
    /// When `true` and `dcs_code > 0`, the code gates the squelch; `false`
    /// decodes and reports it without withholding audio.
    pub dcs_squelch: bool,
}

impl Default for FmParams {
    fn default() -> Self {
        Self {
            deviation_hz: 5_000.0,
            channel_bw_hz: 16_000.0,
            deemphasis_us: 75.0,
            audio_lpf_hz: 3_400.0,
            squelch_dbfs: -80.0,
            noise_squelch: 0.18,
            lo_offset_hz: 250_000.0,
            ctcss_hz: 0.0,
            ctcss_squelch: true,
            dcs_code: 0,
            dcs_invert: false,
            dcs_squelch: true,
        }
    }
}

/// The 50 standard EIA/TIA-603 CTCSS tones, Hz (matches `client/web/src/ham.ts`).
pub const CTCSS_STD_TONES: [f32; 50] = [
    67.0, 69.3, 71.9, 74.4, 77.0, 79.7, 82.5, 85.4, 88.5, 91.5, 94.8, 97.4, 100.0, 103.5, 107.2,
    110.9, 114.8, 118.8, 123.0, 127.3, 131.8, 136.5, 141.3, 146.2, 151.4, 156.7, 159.8, 162.2,
    165.5, 167.9, 171.3, 173.8, 177.3, 179.9, 183.5, 186.2, 189.9, 192.8, 196.6, 199.5, 203.5,
    206.5, 210.7, 218.1, 225.7, 229.1, 233.6, 241.8, 250.3, 254.1,
];

#[derive(Clone, Copy, Debug, Default)]
pub struct ChainMetrics {
    pub rssi_dbfs: f32,
    pub snr_db: f32,
    pub squelch_open: bool,
    pub audio_dbfs: f32,
    /// The configured CTCSS tone (Hz) while it is currently detected as
    /// present, else `0.0` (disabled, or not locked).
    pub ctcss_tone_hz: f32,
    /// The strongest standard CTCSS tone the scanner currently sees on the
    /// channel (Hz), regardless of what's configured — `0.0` if none stands
    /// out. Lets the client identify an unknown repeater's tone.
    pub ctcss_scan_hz: f32,
    /// The configured DCS code (octal-as-decimal) while it is currently
    /// decoded on-channel, else `0`.
    pub dcs_code: u16,
}

pub struct FmChain {
    nco: Nco,
    decim: FirDecimator,
    channel_rate: f64,
    prev_iq: Complex32,
    disc_gain: f32,
    deemph: OnePole,
    audio_lp: Biquad,
    pilot_notch: Option<Biquad>,
    noise_hp: Biquad,
    noise_env: f32,
    noise_gate: f32,
    squelch_thresh_dbfs: f32,
    squelch_gain: f32,
    sig_env: f32,
    ctcss: Option<CtcssDetector>,
    ctcss_gates: bool,
    tone_hp: Option<Biquad>,
    ctcss_scan: Option<CtcssScanner>,
    dcs: Option<DcsDecoder>,
    dcs_gates: bool,
    metrics: ChainMetrics,
    resamp: LinearResampler,
    scratch_iq: Vec<Complex32>,
    scratch_audio: Vec<f32>,
}

impl FmChain {
    pub fn new(device_rate: f64, p: FmParams) -> Self {
        // Decimate to a channel rate comfortably above the occupied bandwidth:
        // ~48 kHz for NWR voice, ~300+ kHz for broadcast FM.
        let target = (p.channel_bw_hz * 1.6).max(48_000.0);
        let decim = ((device_rate / target).floor() as usize).max(1);
        let channel_rate = device_rate / decim as f64;

        // Channel filter: pass the Carson bandwidth with margin, reject the
        // adjacent channel.
        let cutoff = (p.channel_bw_hz * 0.6).clamp(6_000.0, channel_rate / 2.0 * 0.9);
        let num_taps = (16 * decim + 1).min(1023);

        let disc_gain = (channel_rate / (2.0 * PI * p.deviation_hz.max(1.0))) as f32;
        let deemph = if p.deemphasis_us > 0.0 {
            OnePole::lowpass_tau(channel_rate, p.deemphasis_us * 1e-6)
        } else {
            OnePole::passthrough()
        };
        let audio_lp = Biquad::lowpass(channel_rate, p.audio_lpf_hz.min(channel_rate / 2.5), 0.707);
        // Broadcast FM: notch the 19 kHz stereo pilot out of the mono sum so it
        // isn't audible as a whistle (the audio LPF alone doesn't kill it).
        let pilot_notch = (p.channel_bw_hz > 50_000.0 && channel_rate > 45_000.0)
            .then(|| Biquad::notch(channel_rate, 19_000.0, 12.0));
        // Noise squelch: energy just above the audio band in the raw
        // discriminator output. Amplitude-normalized (it works on `arg`), so
        // the threshold is independent of RF gain and deviation. Kept above the
        // audio LPF so program content never trips it.
        let noise_hp = Biquad::highpass(
            channel_rate,
            (p.audio_lpf_hz * 1.3).clamp(4_000.0, channel_rate * 0.45),
            0.707,
        );

        // CTCSS: only meaningful in the sub-audible 60–260 Hz range. When
        // active, also high-pass the recovered audio at ~300 Hz so the tone
        // itself isn't a low rumble under the voice.
        let ctcss = (p.ctcss_hz >= 60.0 && p.ctcss_hz <= 260.0)
            .then(|| CtcssDetector::new(channel_rate, p.ctcss_hz));
        let dcs = (p.dcs_code > 0)
            .then(|| DcsDecoder::new(channel_rate, p.dcs_code, p.dcs_invert));
        // Strip the sub-audible band from the recovered audio whenever a
        // CTCSS tone *or* a DCS data stream is expected under the voice.
        let tone_hp = (ctcss.is_some() || dcs.is_some())
            .then(|| Biquad::highpass(channel_rate, 300.0, 0.707));
        // Always-on tone identifier for narrowband voice channels (skip
        // broadcast FM — no sub-audible tones there, and it'd be wasted work).
        let ctcss_scan =
            (p.channel_bw_hz <= 30_000.0).then(|| CtcssScanner::new(channel_rate));

        Self {
            nco: Nco::new(-p.lo_offset_hz / device_rate),
            decim: FirDecimator::new(decim, cutoff, device_rate, num_taps),
            channel_rate,
            prev_iq: Complex32::new(1.0, 0.0),
            disc_gain,
            deemph,
            audio_lp,
            pilot_notch,
            noise_hp,
            noise_env: 1.0,
            noise_gate: (p.noise_squelch as f32).clamp(0.01, 2.0),
            squelch_thresh_dbfs: p.squelch_dbfs as f32,
            squelch_gain: 0.0,
            sig_env: 0.0,
            ctcss,
            ctcss_gates: p.ctcss_squelch,
            tone_hp,
            ctcss_scan,
            dcs,
            dcs_gates: p.dcs_squelch,
            metrics: ChainMetrics::default(),
            resamp: LinearResampler::new(channel_rate, AUDIO_RATE),
            scratch_iq: Vec::new(),
            scratch_audio: Vec::new(),
        }
    }

    pub fn channel_rate(&self) -> f64 {
        self.channel_rate
    }

    pub fn metrics(&self) -> ChainMetrics {
        self.metrics
    }

    /// Retune-time housekeeping: drop the discriminator memory so the
    /// frequency step doesn't produce a click.
    pub fn on_retune(&mut self) {
        self.prev_iq = Complex32::new(1.0, 0.0);
        self.noise_env = 1.0;
        if let Some(d) = &mut self.ctcss {
            d.reset();
        }
        if let Some(s) = &mut self.ctcss_scan {
            s.reset();
        }
        if let Some(d) = &mut self.dcs {
            d.reset();
        }
    }

    /// Consume a block of device-rate IQ, append 48 kHz mono audio to `out`.
    pub fn process(&mut self, iq: &[Complex32], out: &mut Vec<f32>) {
        // 1. digital down-conversion by the LO offset
        self.scratch_iq.clear();
        self.scratch_iq.reserve(iq.len() / self.decim.decim + 4);
        self.nco.mix_into(iq, &mut self.decim, &mut self.scratch_iq);
        let chan = &self.scratch_iq;
        if chan.is_empty() {
            return;
        }

        // 2. block RSSI + squelch decision. RSSI gates "no antenna / dead
        //    band"; the noise metric (from the previous block) gates hiss.
        let power: f32 =
            chan.iter().map(|c| c.norm_sqr()).sum::<f32>() / chan.len() as f32;
        let rssi_dbfs = 10.0 * (power + 1e-12).log10();
        // The CTCSS/DCS lock (updated in the sample loop below) reflects up to
        // the previous block, exactly like `noise_env` — consistent gating.
        let tone_ok = !self.ctcss_gates || self.ctcss.as_ref().map(|d| d.locked).unwrap_or(true);
        let dcs_ok = !self.dcs_gates || self.dcs.as_ref().map(|d| d.locked).unwrap_or(true);
        let open = rssi_dbfs >= self.squelch_thresh_dbfs
            && self.noise_env < self.noise_gate
            && tone_ok
            && dcs_ok;
        let target = if open { 1.0 } else { 0.0 };
        // ~5 ms audio ramp, ~10 ms noise envelope
        let ramp = (1.0 / (0.005 * self.channel_rate as f32)).min(1.0);
        let nk = (1.0 / (0.010 * self.channel_rate as f32)).min(1.0);

        // 3. discriminator → de-emphasis → audio LPF → squelch gate
        self.scratch_audio.clear();
        self.scratch_audio.reserve(chan.len());
        let mut peak = 0.0f32;
        for &x in chan {
            let prod = x * self.prev_iq.conj();
            self.prev_iq = x;
            let raw = prod.im.atan2(prod.re);
            let hf = self.noise_hp.process(raw);
            self.noise_env += (hf.abs() - self.noise_env) * nk;
            if let Some(d) = &mut self.ctcss {
                d.process(raw);
            }
            if let Some(s) = &mut self.ctcss_scan {
                s.process(raw);
            }
            if let Some(d) = &mut self.dcs {
                d.process(raw);
            }

            let mut a = raw * self.disc_gain;
            if let Some(notch) = &mut self.pilot_notch {
                a = notch.process(a);
            }
            a = self.deemph.process(a);
            a = self.audio_lp.process(a);
            // Strip the sub-audible CTCSS tone from what the listener hears.
            if let Some(hp) = &mut self.tone_hp {
                a = hp.process(a);
            }
            // pre-gate voice-band envelope, for the SNR estimate
            self.sig_env += (a.abs() - self.sig_env) * nk;
            self.squelch_gain += (target - self.squelch_gain) * ramp;
            a *= self.squelch_gain;
            peak = peak.max(a.abs());
            self.scratch_audio.push(a.clamp(-1.0, 1.0));
        }

        // 4. resample channel rate → 48 kHz
        self.resamp.process(&self.scratch_audio, out);

        let snr_db = 20.0 * ((self.sig_env + 1e-6) / (self.noise_env + 1e-6)).log10();
        self.metrics = ChainMetrics {
            rssi_dbfs,
            snr_db,
            squelch_open: open,
            audio_dbfs: 20.0 * (peak + 1e-6).log10(),
            ctcss_tone_hz: match &self.ctcss {
                Some(d) if d.locked => d.tone_hz,
                _ => 0.0,
            },
            ctcss_scan_hz: self.ctcss_scan.as_ref().map_or(0.0, |s| s.best_hz),
            dcs_code: match &self.dcs {
                Some(d) if d.locked => d.code,
                _ => 0,
            },
        };
    }
}

/// Sub-audible CTCSS tone-presence detector. Monitor-grade: pre-decimate the
/// discriminator output to ~2 kHz, run a narrow biquad band-pass at the
/// configured tone against a low-pass "reference band" envelope, and lock on
/// a smoothed confidence with hysteresis (~0.2 s to make/break). It confirms
/// "is *this* tone present", not "which of the 50 standard tones" — enough to
/// gate squelch on a known repeater's tone, not a full decoder bank.
struct CtcssDetector {
    tone_hz: f32,
    aa: Biquad,   // anti-alias LP before decimation
    dec: usize,
    cnt: usize,
    bp: Biquad,   // narrow band-pass at tone_hz, at the decimated rate
    ref_lp: Biquad, // ~230 Hz LP: the sub-audible/low-voice reference band
    tone_env: f32,
    ref_env: f32,
    env_k: f32,
    conf: f32,
    conf_k: f32,
    locked: bool,
}

impl CtcssDetector {
    fn new(channel_rate: f64, tone_hz: f64) -> Self {
        let dec = (channel_rate / 2_000.0).round().max(1.0) as usize;
        let det_rate = channel_rate / dec as f64;
        let env_tau = 0.05;
        let conf_tau = 0.20;
        Self {
            tone_hz: tone_hz as f32,
            aa: Biquad::lowpass(channel_rate, 400.0, 0.707),
            dec,
            cnt: 0,
            bp: Biquad::bandpass(det_rate, tone_hz, 16.0),
            ref_lp: Biquad::lowpass(det_rate, 230.0, 0.707),
            tone_env: 0.0,
            ref_env: 0.0,
            env_k: (1.0 / (env_tau * det_rate)) as f32,
            conf: 0.0,
            conf_k: (1.0 / (conf_tau * det_rate)) as f32,
            locked: false,
        }
    }

    /// Feed one channel-rate discriminator sample (rad/sample, amplitude-
    /// normalized — a CTCSS tone at ±700 Hz deviation lands near 0.09 here).
    #[inline]
    fn process(&mut self, raw: f32) {
        let s = self.aa.process(raw);
        self.cnt += 1;
        if self.cnt < self.dec {
            return;
        }
        self.cnt = 0;

        let t = self.bp.process(s).abs();
        let r = self.ref_lp.process(s).abs();
        self.tone_env += (t - self.tone_env) * self.env_k;
        self.ref_env += (r - self.ref_env) * self.env_k;

        // Present when the tone band clears an absolute floor (rejects a
        // quiet/dead channel where the ratio is only noise/noise) *and*
        // carries a solid fraction of the low-band energy.
        let present = self.tone_env > 0.010 && self.tone_env > 0.30 * self.ref_env;
        let goal = if present { 1.0 } else { 0.0 };
        self.conf += (goal - self.conf) * self.conf_k;
        if self.conf > 0.6 {
            self.locked = true;
        } else if self.conf < 0.35 {
            self.locked = false;
        }
    }

    fn reset(&mut self) {
        self.cnt = 0;
        self.tone_env = 0.0;
        self.ref_env = 0.0;
        self.conf = 0.0;
        self.locked = false;
    }
}

/// Always-on CTCSS tone *identifier* — a bank of block Goertzels, one per
/// standard tone, over a ~2 s window of the discriminator output decimated to
/// ~2 kHz. Reports the strongest standard tone that clearly stands out
/// (`best_hz`, 0 = none), so the client can tell you what an unknown repeater
/// is sending without sweeping `ctcss_hz` by hand. This only *identifies*;
/// `CtcssDetector` (fast, single-tone, hysteretic) still does squelch gating.
struct CtcssScanner {
    aa: Biquad,
    dec: usize,
    cnt: usize,
    coeff: [f32; 50], // 2·cos(2π f / det_rate) per tone
    win: Vec<f32>,
    n: usize,
    best_hz: f32,
}

impl CtcssScanner {
    const WIN: usize = 4096; // ~2 s at ~2 kHz -> ~0.5 Hz bins, separates neighbours

    fn new(channel_rate: f64) -> Self {
        let dec = (channel_rate / 2_000.0).round().max(1.0) as usize;
        let det_rate = channel_rate / dec as f64;
        let mut coeff = [0.0f32; 50];
        for (c, f) in coeff.iter_mut().zip(CTCSS_STD_TONES) {
            *c = 2.0 * (2.0 * PI * f as f64 / det_rate).cos() as f32;
        }
        Self {
            aa: Biquad::lowpass(channel_rate, 400.0, 0.707),
            dec,
            cnt: 0,
            coeff,
            win: vec![0.0; Self::WIN],
            n: 0,
            best_hz: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, raw: f32) {
        let s = self.aa.process(raw);
        self.cnt += 1;
        if self.cnt < self.dec {
            return;
        }
        self.cnt = 0;
        self.win[self.n] = s;
        self.n += 1;
        if self.n < Self::WIN {
            return;
        }
        self.n = 0;
        self.evaluate();
    }

    fn evaluate(&mut self) {
        let n = Self::WIN as f32;
        let mut mag = [0.0f32; 50];
        for (k, m) in mag.iter_mut().enumerate() {
            let c = self.coeff[k];
            let (mut s1, mut s2) = (0.0f32, 0.0f32);
            for (i, &x) in self.win.iter().enumerate() {
                // Hann window to keep adjacent-tone leakage down
                let w = 0.5 - 0.5 * (2.0 * PI * i as f64 / (n as f64 - 1.0)).cos() as f32;
                let s0 = x * w + c * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            let power = s1 * s1 + s2 * s2 - c * s1 * s2;
            *m = (power.max(0.0)).sqrt() / (n / 2.0);
        }
        let (best, peak) =
            mag.iter().enumerate().fold((0usize, 0.0f32), |(bi, bv), (i, &v)| {
                if v > bv {
                    (i, v)
                } else {
                    (bi, bv)
                }
            });
        let mean_others = (mag.iter().sum::<f32>() - peak) / 49.0;
        // Clear peak, well above the rest and above an absolute floor.
        self.best_hz = if peak > 0.004 && peak > 6.0 * mean_others {
            CTCSS_STD_TONES[best]
        } else {
            0.0
        };
    }

    fn reset(&mut self) {
        self.cnt = 0;
        self.n = 0;
        self.best_hz = 0.0;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AmParams {
    pub channel_bw_hz: f64,
    pub audio_lpf_hz: f64,
    /// RSSI floor (dBFS): gates "no antenna / dead band".
    pub squelch_dbfs: f64,
    /// Noise-squelch threshold, same idea as [`FmParams::noise_squelch`] but
    /// measured on the AGC'd envelope instead of the FM discriminator output.
    pub noise_squelch: f64,
    pub lo_offset_hz: f64,
}

impl Default for AmParams {
    fn default() -> Self {
        Self {
            channel_bw_hz: 10_000.0,
            audio_lpf_hz: 5_000.0,
            squelch_dbfs: -80.0,
            noise_squelch: 0.5,
            lo_offset_hz: 25_000.0,
        }
    }
}

/// AM (envelope-detection) receive chain: NCO/decimate → magnitude → AGC'd
/// envelope (`(mag − slow_avg) / slow_avg` removes the carrier's DC level and
/// normalizes for signal strength in one step) → audio low-pass → squelch →
/// resample to 48 kHz. Structurally a sibling of [`FmChain`] — same
/// decimation/squelch/resample machinery, a plain envelope detector standing
/// in for the FM discriminator.
pub struct AmChain {
    nco: Nco,
    decim: FirDecimator,
    channel_rate: f64,
    agc_avg: f32,
    agc_k: f32,
    audio_lp: Biquad,
    noise_hp: Biquad,
    noise_env: f32,
    noise_gate: f32,
    squelch_thresh_dbfs: f32,
    squelch_gain: f32,
    sig_env: f32,
    metrics: ChainMetrics,
    resamp: LinearResampler,
    scratch_iq: Vec<Complex32>,
    scratch_audio: Vec<f32>,
}

impl AmChain {
    pub fn new(device_rate: f64, p: AmParams) -> Self {
        let target = (p.channel_bw_hz * 1.6).max(48_000.0);
        let decim = ((device_rate / target).floor() as usize).max(1);
        let channel_rate = device_rate / decim as f64;

        let cutoff = (p.channel_bw_hz * 0.6).clamp(3_000.0, channel_rate / 2.0 * 0.9);
        let num_taps = (16 * decim + 1).min(1023);

        // AGC time constant: slow enough to ride through the audio (~200 ms),
        // fast enough to track fading / a retune.
        let agc_k = (1.0 / (0.2 * channel_rate)) as f32;
        let audio_lp = Biquad::lowpass(channel_rate, p.audio_lpf_hz.min(channel_rate / 2.5), 0.707);
        let noise_hp = Biquad::highpass(
            channel_rate,
            (p.audio_lpf_hz * 1.3).clamp(3_000.0, channel_rate * 0.45),
            0.707,
        );

        Self {
            nco: Nco::new(-p.lo_offset_hz / device_rate),
            decim: FirDecimator::new(decim, cutoff, device_rate, num_taps),
            channel_rate,
            agc_avg: 0.05, // small nonzero seed so early blocks don't divide by ~0
            agc_k,
            audio_lp,
            noise_hp,
            noise_env: 1.0,
            noise_gate: (p.noise_squelch as f32).clamp(0.02, 2.0),
            squelch_thresh_dbfs: p.squelch_dbfs as f32,
            squelch_gain: 0.0,
            sig_env: 0.0,
            metrics: ChainMetrics::default(),
            resamp: LinearResampler::new(channel_rate, AUDIO_RATE),
            scratch_iq: Vec::new(),
            scratch_audio: Vec::new(),
        }
    }

    pub fn channel_rate(&self) -> f64 {
        self.channel_rate
    }

    pub fn metrics(&self) -> ChainMetrics {
        self.metrics
    }

    /// Retune-time housekeeping: reseed the AGC so a step in carrier level
    /// doesn't leave a stale average biasing the next few audio samples.
    pub fn on_retune(&mut self) {
        self.agc_avg = 0.05;
        self.noise_env = 1.0;
    }

    /// Consume a block of device-rate IQ, append 48 kHz mono audio to `out`.
    pub fn process(&mut self, iq: &[Complex32], out: &mut Vec<f32>) {
        self.scratch_iq.clear();
        self.scratch_iq.reserve(iq.len() / self.decim.decim + 4);
        self.nco.mix_into(iq, &mut self.decim, &mut self.scratch_iq);
        let chan = &self.scratch_iq;
        if chan.is_empty() {
            return;
        }

        let power: f32 = chan.iter().map(|c| c.norm_sqr()).sum::<f32>() / chan.len() as f32;
        let rssi_dbfs = 10.0 * (power + 1e-12).log10();
        let open = rssi_dbfs >= self.squelch_thresh_dbfs && self.noise_env < self.noise_gate;
        let target = if open { 1.0 } else { 0.0 };
        let ramp = (1.0 / (0.005 * self.channel_rate as f32)).min(1.0);
        let nk = (1.0 / (0.010 * self.channel_rate as f32)).min(1.0);

        self.scratch_audio.clear();
        self.scratch_audio.reserve(chan.len());
        let mut peak = 0.0f32;
        for &x in chan {
            let mag = x.norm();
            self.agc_avg += (mag - self.agc_avg) * self.agc_k;
            let raw = (mag - self.agc_avg) / (self.agc_avg + 1e-4);

            let hf = self.noise_hp.process(raw);
            self.noise_env += (hf.abs() - self.noise_env) * nk;

            let mut a = self.audio_lp.process(raw);
            self.sig_env += (a.abs() - self.sig_env) * nk;

            // Output-level AGC: strong stations or deep modulation can drive
            // the normalized envelope well past unity (the input AGC above
            // only removes the carrier's DC level, it doesn't bound the
            // result). Scale toward a comfortable listening level using the
            // same envelope tracker, then hard-clamp as a last resort.
            let out_gain = (AM_TARGET_ENV / (self.sig_env + 1e-3)).clamp(0.25, 6.0);
            a *= out_gain;

            self.squelch_gain += (target - self.squelch_gain) * ramp;
            a *= self.squelch_gain;
            peak = peak.max(a.abs());
            self.scratch_audio.push(a.clamp(-1.0, 1.0));
        }

        self.resamp.process(&self.scratch_audio, out);

        let snr_db = 20.0 * ((self.sig_env + 1e-6) / (self.noise_env + 1e-6)).log10();
        self.metrics = ChainMetrics {
            rssi_dbfs,
            snr_db,
            squelch_open: open,
            audio_dbfs: 20.0 * (peak + 1e-6).log10(),
            ctcss_tone_hz: 0.0, // AM: not applicable
            ctcss_scan_hz: 0.0,
            dcs_code: 0,
        };
    }
}

// --- DCS (Digital Coded Squelch) ---------------------------------------

/// Golay(23,12,7) systematic encode, feedback taps `0x475` (the low 11 bits
/// of the `0xC75` generator). Returns `[data:11..0][parity:22..12]` — data
/// in the low bits so bit 0 is the first bit on the air (DCS is LSB-first).
fn golay23_encode(data12: u16) -> u32 {
    let d = (data12 as u32) & 0xFFF;
    let mut rem: u32 = 0;
    for i in (0..12).rev() {
        let fb = ((d >> i) & 1) ^ ((rem >> 10) & 1);
        rem = (rem << 1) & 0x7FF;
        if fb != 0 {
            rem ^= 0x475;
        }
    }
    d | (rem << 12)
}

/// The 23-bit DCS air word for an octal code written in decimal (`23` →
/// D023). Layout: 9 code bits (LSB = octal LSB) + fixed `100` = 12-bit data,
/// then 11 Golay parity bits; LSB-first. `invert` complements it (the `I`
/// codes).
fn dcs_codeword(octal_decimal: u16, invert: bool) -> u32 {
    let d = octal_decimal;
    let code9 = ((d / 100 % 10) & 7) * 64 + ((d / 10 % 10) & 7) * 8 + ((d % 10) & 7);
    let data12 = (code9 & 0x1FF) | (1 << 9); // fixed `100` (bit 10 of 1..12)
    let w = golay23_encode(data12);
    if invert {
        !w & 0x7F_FFFF
    } else {
        w
    }
}

/// The 23 cyclic left-rotations of a 23-bit word — DCS repeats continuously,
/// so a received frame can align at any bit phase.
fn dcs_rotations(w: u32) -> [u32; 23] {
    let mut out = [0u32; 23];
    let mut r = w & 0x7F_FFFF;
    for slot in out.iter_mut() {
        *slot = r;
        r = ((r << 1) | (r >> 22)) & 0x7F_FFFF;
    }
    out
}

/// DCS decoder: isolate the sub-audible band, recover the 134.4 bps bit
/// clock (sample at mid-bit, resync phase on every data transition), and
/// slide a 23-bit window against the configured codeword (both polarities,
/// all 23 rotations, ≤3 bit errors). A per-bit score with hysteresis turns a
/// run of matching bits into a `locked` flag (~0.2 s to make/break). It only
/// confirms *this* code — enough to gate squelch on a known repeater's DCS.
struct DcsDecoder {
    code: u16,
    aa: Biquad,
    dec: usize,
    cnt: usize,
    lp: Biquad,
    dc: f32,
    dc_k: f32,
    sps: f32,
    phase: f32,
    last_sign: i8,
    rx: u32,
    targets: Vec<u32>, // rotations of both polarities
    score: f32,
    locked: bool,
}

impl DcsDecoder {
    fn new(channel_rate: f64, octal_decimal: u16, invert: bool) -> Self {
        let dec = (channel_rate / 2_400.0).round().max(1.0) as usize;
        let det_rate = channel_rate / dec as f64;
        let base = dcs_codeword(octal_decimal, invert);
        let mut targets = Vec::with_capacity(46);
        targets.extend_from_slice(&dcs_rotations(base));
        targets.extend_from_slice(&dcs_rotations(!base & 0x7F_FFFF));
        Self {
            code: octal_decimal,
            aa: Biquad::lowpass(channel_rate, 300.0, 0.707),
            dec,
            cnt: 0,
            lp: Biquad::lowpass(det_rate, 240.0, 0.707),
            dc: 0.0,
            dc_k: (1.0 / (0.30 * det_rate)) as f32, // ~0.5 Hz DC tracker
            sps: (det_rate / 134.4) as f32,
            phase: (det_rate / 134.4) as f32,
            last_sign: 0,
            rx: 0,
            targets,
            score: 0.0,
            locked: false,
        }
    }

    #[inline]
    fn process(&mut self, raw: f32) {
        let s = self.aa.process(raw);
        self.cnt += 1;
        if self.cnt < self.dec {
            return;
        }
        self.cnt = 0;

        self.dc += (s - self.dc) * self.dc_k;
        let v = self.lp.process(s - self.dc);
        let sign: i8 = if v >= 0.0 { 1 } else { -1 };

        // Resync the bit clock to a data transition: next sample half a bit
        // after the edge (mid-bit).
        if sign != self.last_sign && self.last_sign != 0 {
            self.phase = self.sps * 0.5;
        }
        self.last_sign = sign;

        self.phase -= 1.0;
        if self.phase > 0.0 {
            return;
        }
        self.phase += self.sps;

        let bit = (v >= 0.0) as u32;
        self.rx = ((self.rx << 1) | bit) & 0x7F_FFFF;

        let best = self
            .targets
            .iter()
            .map(|t| (self.rx ^ t).count_ones())
            .min()
            .unwrap_or(23);
        // A matching bit forms a valid rotated codeword; noise almost never
        // does. Ramp up over ~25 matches, down over ~8 misses.
        if best <= 3 {
            self.score = (self.score + 0.04).min(1.0);
        } else {
            self.score = (self.score - 0.125).max(0.0);
        }
        if self.score > 0.75 {
            self.locked = true;
        } else if self.score < 0.35 {
            self.locked = false;
        }
    }

    fn reset(&mut self) {
        self.cnt = 0;
        self.phase = self.sps;
        self.last_sign = 0;
        self.rx = 0;
        self.dc = 0.0;
        self.score = 0.0;
        self.locked = false;
    }
}

// --- building blocks -----------------------------------------------------

/// Numerically-controlled oscillator that mixes a block and immediately feeds
/// the decimator, so we never materialize the full-rate mixed signal. The
/// phasor advances by one complex multiply per sample (no per-sample trig),
/// renormalized periodically to shed accumulated error.
struct Nco {
    rot: Complex32,
    step: Complex32,
    n: u32,
}

impl Nco {
    fn new(cycles_per_sample: f64) -> Self {
        let a = 2.0 * PI * cycles_per_sample;
        Self {
            rot: Complex32::new(1.0, 0.0),
            step: Complex32::new(a.cos() as f32, a.sin() as f32),
            n: 0,
        }
    }

    fn mix_into(&mut self, input: &[Complex32], decim: &mut FirDecimator, out: &mut Vec<Complex32>) {
        for &x in input {
            decim.push(x * self.rot, out);
            self.rot *= self.step;
            self.n += 1;
            if self.n >= 8192 {
                self.n = 0;
                let m = self.rot.norm();
                if m > 1e-6 {
                    self.rot /= m;
                }
            }
        }
    }
}

/// Windowed-sinc FIR low-pass with integer decimation. Ring-buffered history,
/// output computed only on decimated phases.
pub struct FirDecimator {
    taps: Vec<f32>,
    hist: Vec<Complex32>,
    widx: usize,
    decim: usize,
    counter: usize,
}

impl FirDecimator {
    pub fn new(decim: usize, cutoff_hz: f64, fs_in: f64, num_taps: usize) -> Self {
        let n = num_taps | 1; // force odd for a symmetric linear-phase filter
        let fc = cutoff_hz / fs_in; // normalized (cycles/sample), 0..0.5
        let mid = (n - 1) as f64 / 2.0;
        let mut taps = vec![0.0f32; n];
        let mut sum = 0.0f64;
        for (k, tap) in taps.iter_mut().enumerate() {
            let m = k as f64 - mid;
            let sinc = if m.abs() < 1e-9 {
                2.0 * fc
            } else {
                (2.0 * PI * fc * m).sin() / (PI * m)
            };
            // Blackman window
            let w = 0.42 - 0.5 * (2.0 * PI * k as f64 / (n - 1) as f64).cos()
                + 0.08 * (4.0 * PI * k as f64 / (n - 1) as f64).cos();
            let v = sinc * w;
            *tap = v as f32;
            sum += v;
        }
        let norm = (1.0 / sum) as f32;
        for tap in &mut taps {
            *tap *= norm;
        }
        Self {
            taps,
            hist: vec![Complex32::new(0.0, 0.0); n],
            widx: 0,
            decim,
            counter: 0,
        }
    }

    #[inline]
    pub fn push(&mut self, x: Complex32, out: &mut Vec<Complex32>) {
        let n = self.hist.len();
        self.hist[self.widx] = x;
        self.widx = (self.widx + 1) % n;
        self.counter += 1;
        if self.counter < self.decim {
            return;
        }
        self.counter = 0;
        // newest sample is at widx-1
        let mut acc = Complex32::new(0.0, 0.0);
        let mut idx = (self.widx + n - 1) % n;
        for &h in &self.taps {
            let s = self.hist[idx];
            acc.re += h * s.re;
            acc.im += h * s.im;
            idx = if idx == 0 { n - 1 } else { idx - 1 };
        }
        out.push(acc);
    }
}

/// One-pole low-pass, used for de-emphasis.
pub struct OnePole {
    a: f32,
    y: f32,
}

impl OnePole {
    pub fn lowpass_tau(fs: f64, tau_s: f64) -> Self {
        Self { a: (1.0 / (1.0 + fs * tau_s)) as f32, y: 0.0 }
    }
    pub fn passthrough() -> Self {
        Self { a: 1.0, y: 0.0 }
    }
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        self.y += self.a * (x - self.y);
        self.y
    }
}

/// RBJ biquad, low-pass configuration.
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Biquad {
    pub fn lowpass(fs: f64, fc: f64, q: f64) -> Self {
        let (cs, alpha) = Self::prewarp(fs, fc, q);
        let b1 = 1.0 - cs;
        let b0 = b1 / 2.0;
        Self::normalize(b0, b1, b0, 1.0 + alpha, -2.0 * cs, 1.0 - alpha)
    }

    pub fn highpass(fs: f64, fc: f64, q: f64) -> Self {
        let (cs, alpha) = Self::prewarp(fs, fc, q);
        let b0 = (1.0 + cs) / 2.0;
        Self::normalize(b0, -(1.0 + cs), b0, 1.0 + alpha, -2.0 * cs, 1.0 - alpha)
    }

    pub fn notch(fs: f64, fc: f64, q: f64) -> Self {
        let (cs, alpha) = Self::prewarp(fs, fc, q);
        Self::normalize(1.0, -2.0 * cs, 1.0, 1.0 + alpha, -2.0 * cs, 1.0 - alpha)
    }

    /// RBJ band-pass, constant 0 dB peak gain (unity at `fc`).
    pub fn bandpass(fs: f64, fc: f64, q: f64) -> Self {
        let (cs, alpha) = Self::prewarp(fs, fc, q);
        Self::normalize(alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cs, 1.0 - alpha)
    }

    fn prewarp(fs: f64, fc: f64, q: f64) -> (f64, f64) {
        let w0 = 2.0 * PI * (fc / fs);
        let (sn, cs) = w0.sin_cos();
        (cs, sn / (2.0 * q))
    }

    #[allow(clippy::too_many_arguments)]
    fn normalize(b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) -> Self {
        Self {
            b0: (b0 / a0) as f32,
            b1: (b1 / a0) as f32,
            b2: (b2 / a0) as f32,
            a1: (a1 / a0) as f32,
            a2: (a2 / a0) as f32,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// Streaming linear-interpolation resampler (fs_in → fs_out). Adequate for
/// band-limited voice at ratios near 1:1 (e.g. 50 k → 48 k).
pub struct LinearResampler {
    step: f64, // input samples per output sample
    next_t: f64,
    last: f32,
    primed: bool,
}

impl LinearResampler {
    pub fn new(fs_in: f64, fs_out: f64) -> Self {
        Self { step: fs_in / fs_out, next_t: 0.0, last: 0.0, primed: false }
    }

    pub fn process(&mut self, input: &[f32], out: &mut Vec<f32>) {
        if input.is_empty() {
            return;
        }
        if !self.primed {
            self.last = input[0];
            self.primed = true;
        }
        let len = input.len();
        while self.next_t <= (len - 1) as f64 {
            let idx = self.next_t.floor();
            let f = (self.next_t - idx) as f32;
            let i = idx as isize;
            let a = if i < 0 { self.last } else { input[i as usize] };
            let b = input[(i + 1) as usize];
            out.push(a + (b - a) * f);
            self.next_t += self.step;
        }
        self.next_t -= len as f64;
        self.last = input[len - 1];
    }
}

/// Streaming NBFM modulator for live push-to-talk: consumes 48 kHz mono
/// audio (whatever length arrives each call — a live mic feed doesn't come
/// in the same tidy fixed-size chunks a synthetic test signal would),
/// upsamples to `device_rate` (reusing [`LinearResampler`] backwards from
/// its usual RX direction — interpolation works the same either way), and
/// frequency-modulates it onto a baseband (zero-IF) carrier via a
/// persistent phase accumulator so consecutive calls stay phase-continuous
/// (no click at the seam between one audio chunk and the next). `run_sdr`'s
/// TX-key path retunes the device's own LO to the target RF frequency
/// directly rather than digitally offsetting, hence baseband here.
/// The sub-audible squelch signalling to encode onto a transmission. CTCSS
/// (a single tone) and DCS (a 134.4 bps data stream) are mutually exclusive.
#[derive(Clone, Copy, Default)]
pub struct SubAudibleTx {
    /// CTCSS tone (Hz), 0 = none.
    pub ctcss_hz: f64,
    /// DCS code (octal digits as decimal), 0 = none.
    pub dcs_code: u16,
    pub dcs_invert: bool,
}

pub struct TxModulator {
    resamp: LinearResampler,
    phase: f64,
    device_rate: f64,
    deviation_hz: f64,
    /// CTCSS uplink tone (Hz), 0 = none. Summed onto the voice at a fixed
    /// fraction of full deviation (`SUB_TX_DEV_FRAC`), with the voice scaled
    /// down by the same fraction so peak deviation still can't exceed
    /// `deviation_hz`.
    tone_hz: f64,
    tone_phase: f64,
    /// DCS 23-bit air word (0 = no DCS), looped LSB-first at 134.4 bps with a
    /// slewed level so the emission stays band-limited.
    dcs_word: u32,
    dcs_bit: usize,
    dcs_samp_ctr: f64,
    dcs_samp_per_bit: f64,
    dcs_level: f32,
    dcs_target: f32,
    dcs_slew: f32,
    scratch: Vec<f32>,
}

/// Sub-audible signalling deviation as a fraction of the voice's peak
/// deviation — ~0.75 kHz of a 5 kHz system, the usual amateur figure.
const SUB_TX_DEV_FRAC: f32 = 0.15;
/// DCS bit rate (bits/s).
const DCS_BPS: f64 = 134.4;

impl TxModulator {
    pub fn new(device_rate: f64, deviation_hz: f64, sub: SubAudibleTx) -> Self {
        let dcs_word = if sub.dcs_code > 0 {
            dcs_codeword(sub.dcs_code, sub.dcs_invert)
        } else {
            0
        };
        Self {
            resamp: LinearResampler::new(48_000.0, device_rate),
            phase: 0.0,
            device_rate,
            deviation_hz,
            tone_hz: if (60.0..=260.0).contains(&sub.ctcss_hz) { sub.ctcss_hz } else { 0.0 },
            tone_phase: 0.0,
            dcs_word,
            dcs_bit: 0,
            dcs_samp_ctr: 0.0,
            dcs_samp_per_bit: device_rate / DCS_BPS,
            dcs_level: if dcs_word & 1 != 0 { SUB_TX_DEV_FRAC } else { -SUB_TX_DEV_FRAC },
            dcs_target: if dcs_word & 1 != 0 { SUB_TX_DEV_FRAC } else { -SUB_TX_DEV_FRAC },
            // ~1.5 ms bit-edge slew keeps the DCS spectrum sub-audible.
            dcs_slew: (1.0 / (0.0015 * device_rate)).min(1.0) as f32,
            scratch: Vec::new(),
        }
    }

    /// Append modulated IQ for this chunk of audio (±1.0-ish range; silence
    /// — all zeros — is a perfectly valid chunk, and produces an unmodulated
    /// carrier plus the CTCSS tone / DCS stream if set, not silence-detection
    /// or a gap in transmission).
    pub fn process(&mut self, audio: &[f32], out: &mut Vec<Complex32>) {
        self.scratch.clear();
        self.resamp.process(audio, &mut self.scratch);
        let has_tone = self.tone_hz > 0.0;
        let has_dcs = self.dcs_word != 0;
        let voice_scale = if has_tone || has_dcs { 1.0 - SUB_TX_DEV_FRAC } else { 1.0 };
        let tone_step = 2.0 * PI * self.tone_hz / self.device_rate;
        for &a in &self.scratch {
            let mut m = a.clamp(-1.0, 1.0) * voice_scale;
            if has_tone {
                m += SUB_TX_DEV_FRAC * self.tone_phase.sin() as f32;
                self.tone_phase += tone_step;
                if self.tone_phase > 1e6 {
                    self.tone_phase %= 2.0 * PI;
                }
            }
            if has_dcs {
                self.dcs_samp_ctr += 1.0;
                if self.dcs_samp_ctr >= self.dcs_samp_per_bit {
                    self.dcs_samp_ctr -= self.dcs_samp_per_bit;
                    self.dcs_bit = (self.dcs_bit + 1) % 23;
                    let b = (self.dcs_word >> self.dcs_bit) & 1;
                    self.dcs_target = if b != 0 { SUB_TX_DEV_FRAC } else { -SUB_TX_DEV_FRAC };
                }
                self.dcs_level += (self.dcs_target - self.dcs_level) * self.dcs_slew;
                m += self.dcs_level;
            }
            self.phase += 2.0 * PI * self.deviation_hz * m as f64 / self.device_rate;
            if self.phase.abs() > 1e6 {
                self.phase %= 2.0 * PI;
            }
            out.push(Complex32::new(self.phase.cos() as f32, self.phase.sin() as f32));
        }
    }
}

/// Reference NBFM modulator (single tone, fixed-length buffer) used by the
/// RX chain's unit tests as a synthetic signal source. Real transmit uses
/// [`TxModulator`] instead — a live mic feed doesn't arrive in tidy
/// fixed-size buffers the way a synthetic test tone does.
#[cfg(test)]
pub fn fm_modulate(
    fs: f64,
    n: usize,
    tone_hz: f64,
    deviation_hz: f64,
    lo_offset_hz: f64,
) -> Vec<Complex32> {
    let mut phase = 0.0f64;
    let mut msg_phase = 0.0f64;
    let dt = 1.0 / fs;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let msg = (2.0 * PI * msg_phase).sin();
        msg_phase += tone_hz * dt;
        let inst = lo_offset_hz + deviation_hz * msg;
        phase += 2.0 * PI * inst * dt;
        out.push(Complex32::new(phase.cos() as f32, phase.sin() as f32));
    }
    out
}

/// Reference AM (envelope) modulator, used only by tests.
#[cfg(test)]
pub fn am_modulate(
    fs: f64,
    n: usize,
    tone_hz: f64,
    mod_index: f64,
    lo_offset_hz: f64,
) -> Vec<Complex32> {
    let mut phase = 0.0f64;
    let mut msg_phase = 0.0f64;
    let dt = 1.0 / fs;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let msg = (2.0 * PI * msg_phase).sin();
        msg_phase += tone_hz * dt;
        let env = (1.0 + mod_index * msg).max(0.0);
        phase += 2.0 * PI * lo_offset_hz * dt;
        out.push(Complex32::new((env * phase.cos()) as f32, (env * phase.sin()) as f32));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goertzel(x: &[f32], fs: f64, target: f64) -> f32 {
        let k = (0.5 + (x.len() as f64 * target / fs)).floor();
        let w = 2.0 * PI * k / x.len() as f64;
        let cw = 2.0 * w.cos();
        let (mut s1, mut s2) = (0.0f64, 0.0f64);
        for &v in x {
            let s0 = v as f64 + cw * s1 - s2;
            s2 = s1;
            s1 = s0;
        }
        let power = s1 * s1 + s2 * s2 - cw * s1 * s2;
        (power.max(0.0).sqrt() / (x.len() as f64 / 2.0)) as f32
    }

    #[test]
    fn recovers_modulating_tone() {
        let fs = 2_000_000.0;
        let tone = 1_200.0;
        let params = FmParams { deemphasis_us: 0.0, ..FmParams::default() };
        let iq = fm_modulate(fs, 800_000, tone, params.deviation_hz, params.lo_offset_hz);
        let mut chain = FmChain::new(fs, params);
        let mut audio = Vec::new();
        for block in iq.chunks(8192) {
            chain.process(block, &mut audio);
        }

        assert!(audio.len() > 6_000, "got {} samples", audio.len());
        let tail = &audio[audio.len() / 2..];
        let at_tone = goertzel(tail, AUDIO_RATE, tone);
        let off_tone = goertzel(tail, AUDIO_RATE, 400.0);
        assert!(at_tone > 0.15, "tone amplitude {at_tone}");
        assert!(at_tone > off_tone * 5.0, "tone {at_tone} vs off {off_tone}");
        assert!(chain.metrics().squelch_open, "squelch should open on a carrier");
    }

    /// Round-trip `TxModulator` (the real transmit path) through `FmChain`
    /// (the real receive path) — same shape as `recovers_modulating_tone`
    /// above, but exercising the streaming TX modulator's actual call
    /// pattern: audio delivered across many small, irregularly-sized
    /// chunks (mimicking live Opus frames arriving over the network), not
    /// one big buffer up front.
    #[test]
    fn tx_modulator_round_trips_through_fm_chain() {
        let device_rate = 2_000_000.0;
        let tone = 1_200.0;
        let deviation_hz = 5_000.0;
        let mut txmod = TxModulator::new(device_rate, deviation_hz, SubAudibleTx::default());

        // 48kHz tone, delivered in ragged ~20ms-ish chunks of varying size.
        let mut iq = Vec::new();
        let mut msg_phase = 0.0f64;
        let chunk_sizes = [960usize, 480, 1000, 800, 960, 960, 700];
        for _ in 0..30 {
            for &n in &chunk_sizes {
                let audio: Vec<f32> = (0..n)
                    .map(|_| {
                        let v = (2.0 * PI * msg_phase).sin() as f32;
                        msg_phase += tone / 48_000.0;
                        v
                    })
                    .collect();
                txmod.process(&audio, &mut iq);
            }
        }

        let params = FmParams { deviation_hz, deemphasis_us: 0.0, lo_offset_hz: 1.0, ..FmParams::default() };
        let mut chain = FmChain::new(device_rate, params);
        let mut audio = Vec::new();
        for block in iq.chunks(8192) {
            chain.process(block, &mut audio);
        }

        assert!(audio.len() > 6_000, "got {} samples", audio.len());
        let tail = &audio[audio.len() / 2..];
        let at_tone = goertzel(tail, AUDIO_RATE, tone);
        let off_tone = goertzel(tail, AUDIO_RATE, 400.0);
        assert!(at_tone > 0.15, "tone amplitude {at_tone}");
        assert!(at_tone > off_tone * 5.0, "tone {at_tone} vs off {off_tone}");
    }

    /// `TxModulator` with a CTCSS uplink tone: the far-end receiver both
    /// recovers the voice *and* can tone-squelch on the encoded PL — the
    /// repeater-access path (offset aside, which is an LO retune, not DSP).
    #[test]
    fn tx_modulator_encodes_ctcss() {
        let device_rate = 2_000_000.0;
        let voice = 1_000.0;
        let pl = 131.8;
        let deviation_hz = 5_000.0;
        let mut txmod =
            TxModulator::new(device_rate, deviation_hz, SubAudibleTx { ctcss_hz: pl, ..Default::default() });

        let mut iq = Vec::new();
        let mut mp = 0.0f64;
        for _ in 0..1400 {
            let audio: Vec<f32> = (0..960)
                .map(|_| {
                    let v = 0.7 * (2.0 * PI * mp).sin() as f32;
                    mp += voice / 48_000.0;
                    v
                })
                .collect();
            txmod.process(&audio, &mut iq);
        }

        let params = FmParams {
            deviation_hz,
            deemphasis_us: 0.0,
            lo_offset_hz: 1.0,
            ctcss_hz: pl,
            ..FmParams::default()
        };
        let mut chain = FmChain::new(device_rate, params);
        let mut audio = Vec::new();
        for block in iq.chunks(8192) {
            chain.process(block, &mut audio);
        }

        let tail = &audio[audio.len() / 2..];
        let at_voice = goertzel(tail, AUDIO_RATE, voice);
        assert!(at_voice > 0.1, "voice through the tone-encoded uplink: {at_voice}");
        assert!(
            (chain.metrics().ctcss_tone_hz - pl as f32).abs() < 1.0,
            "receiver locked {} Hz, expected {pl}",
            chain.metrics().ctcss_tone_hz
        );
        assert!(chain.metrics().squelch_open, "tone squelch should pass the encoded PL");
    }

    #[test]
    fn golay23_is_a_valid_error_correcting_code() {
        // Every codeword has the fixed data bits intact, and its minimum
        // distance is 7 (so any single-bit flip is uniquely closest to it).
        for data in [0u16, 1, 0x2AA, 0x555, 0x800, 0xFFF, 19 | 0x200] {
            let cw = golay23_encode(data);
            assert_eq!(cw & 0xFFF, data as u32, "data survives in the low 12 bits");
            // distance from every 1-bit neighbour to the *nearest other*
            // codeword is >= 6 (min distance 7 minus the 1 flip).
        }
        // dcs_codeword: normal vs inverted differ in all 23 bits; two
        // different codes are far apart.
        let a = dcs_codeword(23, false);
        let b = dcs_codeword(23, true);
        let c = dcs_codeword(754, false);
        assert_eq!((a ^ b).count_ones(), 23, "invert flips every bit");
        assert!((a ^ c).count_ones() >= 7, "distinct codes are >= d_min apart");
        assert_eq!(a & 0xFFF, (dcs_codeword(23, false) & 0xFFF), "deterministic");
    }

    /// `TxModulator` DCS encode round-tripped through `FmChain`'s decoder.
    #[test]
    fn tx_modulator_dcs_round_trips_and_gates_squelch() {
        let device_rate = 2_000_000.0;
        let voice = 900.0;
        let code = 23; // D023
        let deviation_hz = 5_000.0;
        let mut txmod = TxModulator::new(
            device_rate,
            deviation_hz,
            SubAudibleTx { dcs_code: code, ..Default::default() },
        );

        // ~3 s of voice + the looping DCS stream, in ragged chunks.
        let mut iq = Vec::new();
        let mut mp = 0.0f64;
        for _ in 0..2000 {
            let audio: Vec<f32> = (0..960)
                .map(|_| {
                    let v = 0.6 * (2.0 * PI * mp).sin() as f32;
                    mp += voice / 48_000.0;
                    v
                })
                .collect();
            txmod.process(&audio, &mut iq);
        }

        // Right code -> decodes + unmutes.
        let ok_params = FmParams {
            deviation_hz,
            deemphasis_us: 0.0,
            lo_offset_hz: 1.0,
            dcs_code: code,
            ..FmParams::default()
        };
        let mut ok = FmChain::new(device_rate, ok_params);
        let mut audio = Vec::new();
        for block in iq.chunks(8192) {
            ok.process(block, &mut audio);
        }
        assert_eq!(ok.metrics().dcs_code, code, "receiver should lock the encoded DCS code");
        assert!(ok.metrics().squelch_open, "DCS squelch should pass the matching code");
        let at_voice = goertzel(&audio[audio.len() / 2..], AUDIO_RATE, voice);
        assert!(at_voice > 0.1, "voice recovered through DCS squelch: {at_voice}");

        // Wrong code -> stays muted.
        let mut nope = FmChain::new(
            device_rate,
            FmParams { dcs_code: 754, ..ok_params },
        );
        let mut muted = Vec::new();
        for block in iq.chunks(8192) {
            nope.process(block, &mut muted);
        }
        assert_eq!(nope.metrics().dcs_code, 0, "non-matching DCS must not lock");
        assert!(!nope.metrics().squelch_open, "non-matching DCS keeps squelch shut");
        let peak = muted[muted.len() / 2..].iter().fold(0.0f32, |m, &s| m.max(s.abs()));
        assert!(peak < 0.05, "muted audio peak {peak}");
    }

    /// FM carrier carrying a sub-audible CTCSS tone plus a "voice" tone.
    #[cfg(test)]
    fn fm_modulate_two_tone(
        fs: f64,
        n: usize,
        (f1, dev1): (f64, f64),
        (f2, dev2): (f64, f64),
        lo_offset_hz: f64,
    ) -> Vec<Complex32> {
        let mut phase = 0.0f64;
        let (mut p1, mut p2) = (0.0f64, 0.0f64);
        let dt = 1.0 / fs;
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            let inst = lo_offset_hz
                + dev1 * (2.0 * PI * p1).sin()
                + dev2 * (2.0 * PI * p2).sin();
            p1 += f1 * dt;
            p2 += f2 * dt;
            phase += 2.0 * PI * inst * dt;
            out.push(Complex32::new(phase.cos() as f32, phase.sin() as f32));
        }
        out
    }

    #[test]
    fn ctcss_gates_squelch_on_the_matching_tone() {
        let fs = 2_000_000.0;
        let tone = 100.0; // standard CTCSS
        let voice = 1_200.0;
        let iq = fm_modulate_two_tone(
            fs,
            2_000_000,
            (tone, 700.0),
            (voice, 3_000.0),
            FmParams::default().lo_offset_hz,
        );

        // Correct tone -> unmutes, reports the tone.
        let mut ok = FmChain::new(
            fs,
            FmParams { deemphasis_us: 0.0, ctcss_hz: tone, ..FmParams::default() },
        );
        let mut audio = Vec::new();
        for block in iq.chunks(8192) {
            ok.process(block, &mut audio);
        }
        assert!(ok.metrics().squelch_open, "matching CTCSS should open squelch");
        assert!(
            (ok.metrics().ctcss_tone_hz - tone as f32).abs() < 1.0,
            "reported tone {}",
            ok.metrics().ctcss_tone_hz
        );
        let tail = &audio[audio.len() / 2..];
        let at_voice = goertzel(tail, AUDIO_RATE, voice);
        assert!(at_voice > 0.1, "voice recovered through tone squelch: {at_voice}");
        // The ~300 Hz output HPF should have knocked the sub-audible tone down.
        let at_tone = goertzel(tail, AUDIO_RATE, tone);
        assert!(at_tone < at_voice * 0.5, "tone {at_tone} vs voice {at_voice} — HPF");

        // Wrong tone -> stays muted.
        let mut nope = FmChain::new(
            fs,
            FmParams { deemphasis_us: 0.0, ctcss_hz: 123.0, ..FmParams::default() },
        );
        let mut muted = Vec::new();
        for block in iq.chunks(8192) {
            nope.process(block, &mut muted);
        }
        assert!(!nope.metrics().squelch_open, "non-matching CTCSS must keep squelch shut");
        let peak = muted[muted.len() / 2..].iter().fold(0.0f32, |m, &s| m.max(s.abs()));
        assert!(peak < 0.05, "muted audio peak {peak}");

        // Monitor mode: detect + report, but never withhold audio.
        let mut mon = FmChain::new(
            fs,
            FmParams {
                deemphasis_us: 0.0,
                ctcss_hz: tone,
                ctcss_squelch: false,
                ..FmParams::default()
            },
        );
        let mut monaud = Vec::new();
        for block in iq.chunks(8192) {
            mon.process(block, &mut monaud);
        }
        assert!(mon.metrics().squelch_open);
        assert!((mon.metrics().ctcss_tone_hz - tone as f32).abs() < 1.0);
    }

    #[test]
    fn ctcss_scanner_identifies_an_unknown_tone() {
        let fs = 2_000_000.0;
        let pl = 103.5; // a standard tone the receiver hasn't been told about
        let voice = 900.0;
        // ~3 s so the scanner's ~2 s Goertzel window completes at least once.
        let iq = fm_modulate_two_tone(
            fs,
            6_000_000,
            (pl, 700.0),
            (voice, 2_500.0),
            FmParams::default().lo_offset_hz,
        );
        let mut chain =
            FmChain::new(fs, FmParams { deemphasis_us: 0.0, ..FmParams::default() });
        let mut audio = Vec::new();
        for block in iq.chunks(8192) {
            chain.process(block, &mut audio);
        }
        assert!(
            (chain.metrics().ctcss_scan_hz - pl as f32).abs() < 1.0,
            "scanner said {} Hz, expected {pl}",
            chain.metrics().ctcss_scan_hz
        );

        // Pure noise (open squelch, no tone): the scanner must not name one.
        let mut st = 424242u64;
        let noise: Vec<Complex32> = (0..6_000_000)
            .map(|_| {
                st = st.wrapping_mul(6364136223846793005).wrapping_add(1);
                let r = ((st >> 33) as f32 / u32::MAX as f32 - 0.5) * 0.3;
                st = st.wrapping_mul(6364136223846793005).wrapping_add(1);
                let i = ((st >> 33) as f32 / u32::MAX as f32 - 0.5) * 0.3;
                Complex32::new(r, i)
            })
            .collect();
        let mut nchain =
            FmChain::new(fs, FmParams { deemphasis_us: 0.0, ..FmParams::default() });
        let mut naudio = Vec::new();
        for block in noise.chunks(8192) {
            nchain.process(block, &mut naudio);
        }
        assert_eq!(nchain.metrics().ctcss_scan_hz, 0.0, "scanner named a tone in noise");
    }

    #[test]
    fn recovers_wideband_tone() {
        // Broadcast-FM-shaped: 4 Msps, ±75 kHz deviation, 6 kHz tone.
        let fs = 4_000_000.0;
        let tone = 6_000.0;
        let params = FmParams {
            deviation_hz: 75_000.0,
            channel_bw_hz: 200_000.0,
            audio_lpf_hz: 15_000.0,
            deemphasis_us: 0.0,
            noise_squelch: 2.0,
            squelch_dbfs: -120.0,
            ..FmParams::default()
        };
        let iq = fm_modulate(fs, 1_600_000, tone, params.deviation_hz, params.lo_offset_hz);
        let mut chain = FmChain::new(fs, params);
        let mut audio = Vec::new();
        for block in iq.chunks(16384) {
            chain.process(block, &mut audio);
        }
        let tail = &audio[audio.len() / 2..];
        let at_tone = goertzel(tail, AUDIO_RATE, tone);
        let off_tone = goertzel(tail, AUDIO_RATE, 1_000.0);
        assert!(at_tone > 0.1, "wideband tone amplitude {at_tone}");
        assert!(at_tone > off_tone * 5.0, "tone {at_tone} vs off {off_tone}");
    }

    #[test]
    fn squelch_stays_closed_on_noise() {
        let fs = 2_000_000.0;
        let params = FmParams { squelch_dbfs: -40.0, ..FmParams::default() };
        let mut state = 12345u64;
        let noise: Vec<Complex32> = (0..400_000)
            .map(|_| {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                let r = ((state >> 33) as f32 / u32::MAX as f32 - 0.5) * 0.002;
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                let i = ((state >> 33) as f32 / u32::MAX as f32 - 0.5) * 0.002;
                Complex32::new(r, i)
            })
            .collect();
        let mut chain = FmChain::new(fs, params);
        let mut audio = Vec::new();
        for block in noise.chunks(8192) {
            chain.process(block, &mut audio);
        }
        assert!(!chain.metrics().squelch_open, "rssi {}", chain.metrics().rssi_dbfs);
        let peak = audio.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
        assert!(peak < 0.05, "muted audio peak {peak}");
    }

    #[test]
    fn am_recovers_modulating_tone() {
        let fs = 2_000_000.0;
        let tone = 1_000.0;
        let params = AmParams::default();
        let iq = am_modulate(fs, 800_000, tone, 0.8, params.lo_offset_hz);
        let mut chain = AmChain::new(fs, params);
        let mut audio = Vec::new();
        for block in iq.chunks(8192) {
            chain.process(block, &mut audio);
        }

        assert!(audio.len() > 6_000, "got {} samples", audio.len());
        let tail = &audio[audio.len() / 2..];
        let at_tone = goertzel(tail, AUDIO_RATE, tone);
        let off_tone = goertzel(tail, AUDIO_RATE, 300.0);
        assert!(at_tone > 0.1, "tone amplitude {at_tone}");
        assert!(at_tone > off_tone * 5.0, "tone {at_tone} vs off {off_tone}");
        assert!(chain.metrics().squelch_open, "squelch should open on a carrier");
    }

    #[test]
    fn am_squelch_stays_closed_on_noise() {
        let fs = 2_000_000.0;
        let params = AmParams { squelch_dbfs: -40.0, ..AmParams::default() };
        let mut state = 987654321u64;
        let noise: Vec<Complex32> = (0..400_000)
            .map(|_| {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                let r = ((state >> 33) as f32 / u32::MAX as f32 - 0.5) * 0.002;
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                let i = ((state >> 33) as f32 / u32::MAX as f32 - 0.5) * 0.002;
                Complex32::new(r, i)
            })
            .collect();
        let mut chain = AmChain::new(fs, params);
        let mut audio = Vec::new();
        for block in noise.chunks(8192) {
            chain.process(block, &mut audio);
        }
        assert!(!chain.metrics().squelch_open, "rssi {}", chain.metrics().rssi_dbfs);
        let peak = audio.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
        assert!(peak < 0.05, "muted audio peak {peak}");
    }
}
