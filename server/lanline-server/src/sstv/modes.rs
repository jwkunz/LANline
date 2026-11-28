//! SSTV mode timing table. All times in seconds; the decoder works in the
//! 16 kHz audio domain (`crate::sstv::demod::AUDIO_RATE`).
//!
//! Timings follow J. L. Barber (N7CXI), "Proposal for SSTV Mode
//! Specifications", Dayton SSTV forum, 2000; a test holds the table to it.
//! `sep` is the 1500 Hz porch / separator between components.

/// How a transmit line's component samples become RGB rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    /// Three components in order → one RGB row. `order` gives the R,G,B slot.
    Rgb { order: [u8; 3] },
    /// Robot 36: each line is a Y scan, a separator and porch, then one colour
    /// scan at half the pixel time: R-Y on even lines, B-Y on odd. A pair of
    /// lines shares its two colour scans.
    Robot36,
    /// PD family: Y(odd) R-Y B-Y Y(even) → two RGB rows from one transmit
    /// line (shared chroma).
    Pd,
}

#[derive(Clone, Copy, Debug)]
pub struct Mode {
    pub name: &'static str,
    pub vis: u8,
    pub width: usize,
    /// Output image height (RGB rows).
    pub height: usize,
    /// 1200 Hz sync pulse length.
    pub sync: f64,
    /// 1500 Hz separator / porch after sync and between components.
    pub sep: f64,
    /// Seconds per pixel within a component scan.
    pub pixel: f64,
    /// Nominal seconds from one sync's leading edge to the next.
    pub line: f64,
    pub color: Color,
    /// Sync comes *before* the first component (Martin, Robot, PD) vs.
    /// Scottie's oddball sync between component 2 and 3.
    pub scottie_sync: bool,
}

/// Robot 36 only: the separator after the Y scan. Its tone says which colour
/// follows (1500 Hz = R-Y, 2300 Hz = B-Y).
pub const ROBOT36_SEP_SECS: f64 = 0.0045;
/// Robot 36 only: the 1900 Hz porch between that separator and the colour scan.
pub const ROBOT36_PORCH_SECS: f64 = 0.0015;

/// Seconds of VIS header sent before every picture: leader (300 ms), break
/// (10 ms), leader (300 ms), then eleven 30 ms bits (start, 8 data, parity,
/// stop). Must match [`crate::sstv::encode::encode`].
pub const VIS_SECS: f64 = 0.300 + 0.010 + 0.300 + 11.0 * 0.030;

impl Mode {
    /// Scan lines actually sent. The PD family carries two image rows in each
    /// transmit line; every other mode sends one line per row.
    pub fn transmit_lines(&self) -> usize {
        match self.color {
            Color::Pd => self.height / 2,
            Color::Rgb { .. } | Color::Robot36 => self.height,
        }
    }

    /// Time taken by the parts of one transmit line. Equals `line`; kept
    /// separate so a test can catch a table entry that disagrees with itself.
    pub fn line_parts_secs(&self) -> f64 {
        let scan = self.width as f64 * self.pixel;
        match self.color {
            // sync, porch, three scans each followed by a gap (Martin) or
            // three scans each preceded by one, with the sync among them
            // (Scottie).
            Color::Rgb { .. } if self.scottie_sync => self.sync + 3.0 * (self.sep + scan),
            Color::Rgb { .. } => self.sync + self.sep + 3.0 * (scan + self.sep),
            Color::Robot36 => {
                self.sync + self.sep + scan + ROBOT36_SEP_SECS + ROBOT36_PORCH_SECS + scan / 2.0
            }
            Color::Pd => self.sync + self.sep + 4.0 * scan,
        }
    }

    /// Nominal on-air time of one picture, VIS header included.
    pub fn duration_secs(&self) -> f64 {
        VIS_SECS + self.line * self.transmit_lines() as f64
    }

    /// Component (sub-scan) count per transmit line.
    pub fn components(&self) -> usize {
        match self.color {
            Color::Rgb { .. } | Color::Robot36 => 3, // Robot36: Y + chroma + (unused slot); handled specially
            Color::Pd => 4,
        }
    }
}

#[allow(clippy::too_many_arguments)]
const fn m(
    name: &'static str,
    vis: u8,
    width: usize,
    height: usize,
    sync: f64,
    sep: f64,
    pixel: f64,
    line: f64,
    color: Color,
    scottie_sync: bool,
) -> Mode {
    Mode { name, vis, width, height, sync, sep, pixel, line, color, scottie_sync }
}

// Component slots as seen sync-to-sync by the decoder.
//   Scottie: [Sync][sep][R][sep][G][sep][B]  → slot0=R slot1=G slot2=B
//   Martin:  [Sync][sep][G][sep][B][sep][R]  → R=slot2 G=slot0 B=slot1
const SCOTTIE_RGB: Color = Color::Rgb { order: [0, 1, 2] };
const MARTIN_RGB: Color = Color::Rgb { order: [2, 0, 1] };

/// Every mode the decoder can render. `by_vis` / `by_key` look them up.
pub const MODES: &[Mode] = &[
    m("Scottie 1", 60, 320, 256, 0.009, 0.0015, 0.0004320, 0.42822, SCOTTIE_RGB, true),
    m("Scottie 2", 56, 320, 256, 0.009, 0.0015, 0.0002752, 0.277692, SCOTTIE_RGB, true),
    m("Scottie DX", 76, 320, 256, 0.009, 0.0015, 0.0010800, 1.050300, SCOTTIE_RGB, true),
    m("Martin 1", 44, 320, 256, 0.004862, 0.000572, 0.0004576, 0.446446, MARTIN_RGB, false),
    m("Martin 2", 40, 320, 256, 0.004862, 0.000572, 0.0002288, 0.226798, MARTIN_RGB, false),
    // Robot 36: SYNC, porch, Y(320 in 88 ms), separator, porch,
    // chroma(320 in 44 ms).
    m("Robot 36", 8, 320, 240, 0.009, 0.003, 0.000275, 0.150, Color::Robot36, false),
    // PD: SYNC, porch, Y-odd, R-Y, B-Y, Y-even  (all full width, same pixel).
    m("PD 120", 95, 640, 496, 0.020, 0.00208, 0.000190, 0.508480, Color::Pd, false),
    m("PD 180", 96, 640, 496, 0.020, 0.00208, 0.000286, 0.754240, Color::Pd, false),
];

pub fn by_vis(vis: u8) -> Option<&'static Mode> {
    MODES.iter().find(|m| m.vis == vis)
}

/// Match the `mode` mode-param string (`robot36`, `scottie1`, `pd120`, …).
pub fn by_key(key: &str) -> Option<&'static Mode> {
    let norm: String = key.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
    MODES.iter().find(|m| {
        let mn: String = m.name.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
        mn == norm
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The published figures: pixel time (ms) and picture time (s, without
    /// the VIS header).
    #[test]
    fn timings_match_the_specification() {
        let spec = [
            ("Scottie 1", 0.4320, 109.6),
            ("Scottie 2", 0.2752, 71.1),
            ("Scottie DX", 1.0800, 268.9),
            ("Martin 1", 0.4576, 114.3),
            ("Martin 2", 0.2288, 58.06),
            ("Robot 36", 88.0 / 320.0, 36.0),
            ("PD 120", 0.190, 126.1),
            ("PD 180", 0.286, 187.1),
        ];
        assert_eq!(spec.len(), MODES.len(), "every mode needs a specification entry");
        for (name, pixel_ms, secs) in spec {
            let m = MODES.iter().find(|m| m.name == name).expect(name);
            assert!((m.pixel * 1000.0 - pixel_ms).abs() < 1e-9, "{name}: pixel {}", m.pixel);
            let picture = m.line * m.transmit_lines() as f64;
            assert!((picture - secs).abs() < 0.06, "{name}: {picture:.3} s, spec {secs}");
        }
    }

    #[test]
    fn each_line_is_the_sum_of_its_parts() {
        for m in MODES {
            let diff = m.line_parts_secs() - m.line;
            assert!(diff.abs() < 1e-9, "{}: parts differ from line by {diff} s", m.name);
        }
    }

    #[test]
    fn vis_lookup() {
        assert_eq!(by_vis(60).unwrap().name, "Scottie 1");
        assert_eq!(by_vis(44).unwrap().name, "Martin 1");
        assert_eq!(by_vis(8).unwrap().name, "Robot 36");
        assert_eq!(by_vis(95).unwrap().name, "PD 120");
        assert!(by_vis(200).is_none());
    }

    #[test]
    fn key_lookup() {
        assert_eq!(by_key("scottie1").unwrap().vis, 60);
        assert_eq!(by_key("Scottie DX").unwrap().vis, 76);
        assert_eq!(by_key("pd120").unwrap().vis, 95);
        assert!(by_key("nonsense").is_none());
    }
}
