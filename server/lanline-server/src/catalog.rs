//! Static catalogs: demodulation modes and built-in presets.

use crate::error::ApiError;
use crate::model::{ModeInfo, ModeParamSpec, Preset};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn num(default: f64, min: f64, max: f64, unit: &'static str) -> ModeParamSpec {
    ModeParamSpec { type_: "number", default, min: Some(min), max: Some(max), enum_: None, unit }
}

fn num_enum(default: f64, choices: &[f64], unit: &'static str) -> ModeParamSpec {
    ModeParamSpec {
        type_: "number",
        default,
        min: None,
        max: None,
        enum_: Some(choices.to_vec()),
        unit,
    }
}

/// The full mode catalog served by `GET /api/v1/modes`.
pub fn modes() -> Vec<ModeInfo> {
    vec![
        ModeInfo {
            id: "nbfm",
            name: "Narrowband FM",
            tx_capable: false,
            params: BTreeMap::from([
                ("deviation_hz", num(5000.0, 1000.0, 15000.0, "Hz")),
                ("channel_bw_hz", num(16000.0, 8000.0, 25000.0, "Hz")),
                ("deemphasis_us", num_enum(75.0, &[0.0, 50.0, 75.0], "us")),
                ("audio_lpf_hz", num(3400.0, 1000.0, 8000.0, "Hz")),
                ("squelch_db", num(-80.0, -120.0, 0.0, "dBFS")),
                ("noise_squelch", num(0.18, 0.02, 2.0, "ratio")),
            ]),
        },
        ModeInfo {
            id: "wbfm",
            name: "Wideband FM (broadcast)",
            tx_capable: false,
            params: BTreeMap::from([
                ("deviation_hz", num(75000.0, 50000.0, 100000.0, "Hz")),
                ("channel_bw_hz", num(200000.0, 120000.0, 256000.0, "Hz")),
                ("deemphasis_us", num_enum(75.0, &[0.0, 50.0, 75.0], "us")),
                ("audio_lpf_hz", num(15000.0, 5000.0, 17000.0, "Hz")),
                ("squelch_db", num(-120.0, -120.0, 0.0, "dBFS")),
                ("noise_squelch", num(2.0, 0.02, 2.0, "ratio")),
            ]),
        },
        ModeInfo {
            id: "am",
            name: "AM (mediumwave / shortwave)",
            tx_capable: false,
            params: BTreeMap::from([
                ("channel_bw_hz", num(10000.0, 6000.0, 16000.0, "Hz")),
                ("audio_lpf_hz", num(5000.0, 2000.0, 8000.0, "Hz")),
                ("squelch_db", num(-80.0, -120.0, 0.0, "dBFS")),
                ("noise_squelch", num(0.5, 0.02, 2.0, "ratio")),
            ]),
        },
        ModeInfo {
            id: "frs",
            name: "FRS (Family Radio Service, 462/467 MHz)",
            tx_capable: true,
            params: BTreeMap::from([
                // 4000/14000 (not the Part 95 narrowband-legal 2500/12500)
                // — live-tuned against a real FRS handheld: the narrowband
                // numbers sounded weak/under-modulated. See
                // docs/architecture.md's PTT section.
                ("deviation_hz", num(4000.0, 1000.0, 5000.0, "Hz")),
                ("channel_bw_hz", num(14000.0, 8000.0, 16000.0, "Hz")),
                // TX-only: linear gain applied to decoded mic PCM before FM
                // modulation (`radio::key_tx`), hard-limited to full scale
                // after, so peak deviation stays capped at `deviation_hz`.
                // getUserMedia audio (esp. on Android WebView) comes in well
                // below full scale; without this the recovered audio on the
                // far radio is very quiet. 2.5 was live-tuned by ear against a
                // handheld — enough lift without clipping speech peaks.
                // Live-tunable like the rest.
                ("tx_mic_gain", num(2.5, 1.0, 32.0, "x")),
                ("deemphasis_us", num_enum(0.0, &[0.0, 50.0, 75.0], "us")),
                ("audio_lpf_hz", num(3000.0, 1000.0, 4000.0, "Hz")),
                ("squelch_db", num(-80.0, -120.0, 0.0, "dBFS")),
                ("noise_squelch", num(0.3, 0.02, 2.0, "ratio")),
            ]),
        },
        ModeInfo {
            id: "ham",
            name: "Amateur NBFM (VHF/UHF FM simplex & repeaters)",
            // Part 97 permits homebrew/experimental gear under an amateur
            // licence (the operator holds Amateur Extra, KZ4AZ). PTT is still
            // gated by `--enable-tx` + a tx-capable device; simplex or through
            // a repeater's input+offset with an encoded CTCSS uplink tone.
            tx_capable: true,
            params: BTreeMap::from([
                // 5 kHz deviation / 16 kHz channel is the de-facto VHF/UHF
                // amateur "narrow-ish" FM (wider than Part 95 FRS, narrower
                // than the 2.5 kHz "true narrowband" some commercial gear
                // uses). Live-tunable against a handheld.
                ("deviation_hz", num(5000.0, 1000.0, 8000.0, "Hz")),
                ("channel_bw_hz", num(16000.0, 8000.0, 25000.0, "Hz")),
                ("deemphasis_us", num_enum(0.0, &[0.0, 50.0, 75.0], "us")),
                ("audio_lpf_hz", num(3400.0, 1000.0, 8000.0, "Hz")),
                ("squelch_db", num(-80.0, -120.0, 0.0, "dBFS")),
                ("noise_squelch", num(0.35, 0.02, 2.0, "ratio")),
                // TX-only, same meaning as `frs`'s: linear gain on decoded mic
                // PCM before FM modulation, hard-limited to full scale after.
                ("tx_mic_gain", num(2.5, 1.0, 32.0, "x")),
                // CTCSS sub-audible tone squelch. 0 = off (carrier squelch
                // only). When set to a standard tone (67.0–254.1 Hz), the
                // channel only unmutes while that tone is present and the
                // recovered audio is high-passed ~300 Hz. `ctcss_squelch` 0
                // detects + reports the tone without gating ("monitor").
                ("ctcss_hz", num(0.0, 0.0, 260.0, "Hz")),
                ("ctcss_squelch", num_enum(1.0, &[0.0, 1.0], "bool")),
                // DCS (Digital Coded Squelch) — the digital alternative to
                // CTCSS. `dcs_code` is the 3 octal digits written in decimal
                // (23 = D023, 754 = D754), 0 = off; `dcs_invert` selects the
                // "I" codes; `dcs_squelch` 0 = monitor. Mutually exclusive
                // with `ctcss_hz` (a tone wins).
                ("dcs_code", num(0.0, 0.0, 777.0, "octal")),
                ("dcs_invert", num_enum(0.0, &[0.0, 1.0], "bool")),
                ("dcs_squelch", num_enum(1.0, &[0.0, 1.0], "bool")),
            ]),
        },
        ModeInfo {
            id: "apt",
            name: "NOAA APT (137 MHz weather satellite)",
            tx_capable: false,
            params: BTreeMap::from([
                ("deviation_hz", num(17000.0, 10000.0, 25000.0, "Hz")),
                ("channel_bw_hz", num(40000.0, 20000.0, 60000.0, "Hz")),
                ("max_lines", num(1200.0, 100.0, 4000.0, "lines")),
            ]),
        },
        ModeInfo {
            id: "sstv",
            name: "SSTV (slow-scan TV — HF SSB / 2 m FM / ISS 145.800)",
            // Transmit is FM-only (2 m amateur SSTV, Part 97); the RX path
            // still does SSB for HF. `POST /sstv/tx` sends an uploaded image
            // or a webcam frame.
            tx_capable: true,
            // `mode` (auto|robot36|scottie1|scottie2|scottiedx|martin1|martin2
            // |pd120|pd180) and `demod` (usb|lsb|fm) are string params the web
            // client sets directly — the catalog only carries the numeric knobs.
            params: BTreeMap::from([
                ("deviation_hz", num(5000.0, 2000.0, 15000.0, "Hz")),
                ("channel_bw_hz", num(16000.0, 6000.0, 40000.0, "Hz")),
                ("bfo_offset_hz", num(0.0, -3000.0, 3000.0, "Hz")),
                ("slant_ppm", num(0.0, -2000.0, 2000.0, "ppm")),
                // TX-only: SDR TX gain, and the FM deviation used when
                // modulating the encoded SSTV audio.
                ("tx_gain_db", num(30.0, 0.0, 89.0, "dB")),
                ("tx_deviation_hz", num(5000.0, 1000.0, 8000.0, "Hz")),
            ]),
        },
        ModeInfo {
            id: "aprs",
            name: "APRS (144.390 MHz packet — position/status/message)",
            tx_capable: true,
            params: BTreeMap::from([
                ("reference_lat", num(0.0, -90.0, 90.0, "deg")),
                ("reference_lon", num(0.0, -180.0, 180.0, "deg")),
                ("max_range_km", num(300.0, 10.0, 2000.0, "km")),
                ("trail_seconds", num(1800.0, 60.0, 21600.0, "s")),
                ("forget_seconds", num(3600.0, 300.0, 86400.0, "s")),
                ("tx_gain_db", num(30.0, 0.0, 89.0, "dB")),
                ("tx_deviation_hz", num(3000.0, 1000.0, 5000.0, "Hz")),
            ]),
        },
        ModeInfo {
            id: "ais",
            name: "AIS (161.975 / 162.025 MHz vessels)",
            tx_capable: false,
            params: BTreeMap::from([
                ("reference_lat", num(0.0, -90.0, 90.0, "deg")),
                ("reference_lon", num(0.0, -180.0, 180.0, "deg")),
                ("max_range_nm", num(60.0, 5.0, 200.0, "NM")),
                ("trail_seconds", num(600.0, 30.0, 3600.0, "s")),
                ("forget_seconds", num(900.0, 60.0, 3600.0, "s")),
            ]),
        },
        ModeInfo {
            id: "adsb",
            name: "ADS-B (1090 MHz aircraft)",
            tx_capable: false,
            params: BTreeMap::from([
                // 0,0 means "no reference" -> global CPR only, no range gate.
                ("reference_lat", num(0.0, -90.0, 90.0, "deg")),
                ("reference_lon", num(0.0, -180.0, 180.0, "deg")),
                ("max_range_nm", num(250.0, 10.0, 500.0, "NM")),
                ("trail_seconds", num(120.0, 10.0, 600.0, "s")),
                ("forget_seconds", num(60.0, 10.0, 600.0, "s")),
                ("fix_errors", num_enum(1.0, &[0.0, 1.0], "bool")),
            ]),
        },
        ModeInfo {
            id: "analysis",
            name: "Receiver Analysis (FFT panadapter + waterfall)",
            tx_capable: false,
            params: BTreeMap::from([
                // Server-side FFT. Everything visual (dynamic range, colour
                // map, zoom) is client-side over the fixed u8 dB window.
                ("fft_size", num_enum(4096.0, &[1024.0, 2048.0, 4096.0, 8192.0, 16384.0], "bins")),
                // 0=Hann, 1=Blackman, 2=Blackman-Harris, 3=rectangular
                ("window", num_enum(0.0, &[0.0, 1.0, 2.0, 3.0], "code")),
                ("frame_rate_hz", num(20.0, 1.0, 60.0, "fps")),
                ("averaging", num(0.5, 0.0, 0.98, "ratio")),
            ]),
        },
        ModeInfo {
            id: "debug_tone",
            name: "Debug Tone (A4 440 Hz)",
            tx_capable: false,
            params: BTreeMap::from([
                ("tone_hz", num(440.0, 20.0, 20000.0, "Hz")),
                ("level_dbfs", num(-12.0, -60.0, -1.0, "dBFS")),
            ]),
        },
    ]
}

/// Settings a mode accepts as words, which the numeric catalog cannot express.
const SSTV_DEMODS: &[&str] = &["usb", "lsb", "fm"];

/// Check client-supplied `mode_params` for `mode` against the catalog. Every
/// key must be one the mode has, with a value of the right type and in range.
/// Returns the first violation as a `422` naming `mode_params.<key>`.
pub fn validate_mode_params(mode: &str, params: &Value) -> Result<(), ApiError> {
    let Some(info) = modes().into_iter().find(|m| m.id == mode) else {
        return Ok(()); // the caller reports unknown modes
    };
    let Some(params) = params.as_object() else {
        return Err(invalid("mode_params", "`mode_params` must be an object".into(), Value::Null));
    };

    for (key, value) in params {
        let field = format!("mode_params.{key}");
        if mode == "sstv" && (key == "demod" || key == "mode") {
            validate_sstv_word(&field, key, value)?;
            continue;
        }
        let Some(spec) = info.params.get(key.as_str()) else {
            let mut known: Vec<&str> = info.params.keys().copied().collect();
            if mode == "sstv" {
                known.extend(["demod", "mode"]);
            }
            return Err(invalid(
                &field,
                format!("mode `{mode}` has no setting `{key}`"),
                json!(known),
            ));
        };
        let Some(n) = value.as_f64() else {
            return Err(invalid(&field, format!("`{key}` must be a number"), json!("number")));
        };
        if let Some(choices) = &spec.enum_ {
            if !choices.iter().any(|c| (c - n).abs() < 1e-9) {
                return Err(invalid(
                    &field,
                    format!("`{key}` = {n} is not an allowed value"),
                    json!(choices),
                ));
            }
        }
        let below = spec.min.is_some_and(|min| n < min);
        let above = spec.max.is_some_and(|max| n > max);
        if below || above {
            return Err(invalid(
                &field,
                format!("`{key}` = {n} is out of range"),
                json!({ "min": spec.min, "max": spec.max }),
            ));
        }
        // A DCS code is octal digits written in decimal: 23 means D023.
        if spec.unit == "octal" && (n.fract() != 0.0 || n.to_string().contains(['8', '9'])) {
            return Err(invalid(
                &field,
                format!("`{key}` = {n} is not a code made of the digits 0-7"),
                json!("octal digits"),
            ));
        }
    }
    Ok(())
}

fn validate_sstv_word(field: &str, key: &str, value: &Value) -> Result<(), ApiError> {
    let word = value.as_str().unwrap_or_default();
    let ok = if key == "demod" {
        SSTV_DEMODS.iter().any(|d| d.eq_ignore_ascii_case(word))
    } else {
        word.eq_ignore_ascii_case("auto") || crate::sstv::modes::by_key(word).is_some()
    };
    if ok {
        return Ok(());
    }
    let allowed = if key == "demod" {
        json!(SSTV_DEMODS)
    } else {
        let mut keys = vec!["auto".to_string()];
        keys.extend(crate::sstv::modes::MODES.iter().map(|m| {
            m.name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_lowercase()
        }));
        json!(keys)
    };
    Err(invalid(field, format!("`{key}` = {value} is not an allowed value"), allowed))
}

fn invalid(field: &str, message: String, allowed: Value) -> ApiError {
    ApiError::invalid_parameter(message).with_details(json!({ "field": field, "allowed": allowed }))
}

/// Default `mode_params` object for a mode id (empty object if unknown).
pub fn default_mode_params(mode: &str) -> Value {
    match modes().into_iter().find(|m| m.id == mode) {
        Some(m) => {
            let mut obj = serde_json::Map::new();
            for (k, spec) in m.params {
                obj.insert(k.to_string(), json!(spec.default));
            }
            Value::Object(obj)
        }
        None => json!({}),
    }
}

/// Built-in, read-only presets served by `GET /api/v1/presets`.
pub fn presets() -> Vec<Preset> {
    vec![Preset {
        id: "noaa-khb29",
        name: "NOAA Weather Radio \u{2014} KHB29 (162.550 MHz)",
        builtin: true,
        config: json!({
            "mode": "nbfm",
            "frequency_hz": 162_550_000,
            "tuner": {
                "sample_rate_hz": 2_000_000,
                "lo_offset_hz": 250_000,
                "gain_elements_db": { "AMP": 0, "LNA": 32, "VGA": 30 }
            },
            "mode_params": {
                "deviation_hz": 5000,
                "channel_bw_hz": 16000,
                "deemphasis_us": 75,
                "audio_lpf_hz": 3400,
                "squelch_db": -80
            }
        }),
    }]
}

/// Capability strings for `GET /api/v1/server` and the beacon. `tx` is added
/// by the caller when the selected device supports it.
pub fn base_capabilities() -> Vec<String> {
    [
        "rx", "webrtc", "nbfm", "wbfm", "am", "frs", "ham", "apt", "sstv", "aprs", "adsb", "ais",
        "analysis", "debug_tone",
    ]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_presets_pass_validation() {
        for m in modes() {
            validate_mode_params(m.id, &default_mode_params(m.id))
                .unwrap_or_else(|e| panic!("{} defaults: {}", m.id, e.message));
        }
        for p in presets() {
            let mode = p.config["mode"].as_str().unwrap();
            validate_mode_params(mode, &p.config["mode_params"])
                .unwrap_or_else(|e| panic!("preset {}: {}", p.id, e.message));
        }
    }

    #[test]
    fn rejects_bad_settings() {
        let bad = [
            ("nbfm", json!({ "deviation_hz": 999_999 })),
            ("nbfm", json!({ "deviation_hz": 10 })),
            ("nbfm", json!({ "deemphasis_us": 60 })),
            ("nbfm", json!({ "squelch": -80 })),
            ("nbfm", json!({ "squelch_db": "-80" })),
            ("nbfm", json!({ "squelch_db": null })),
            ("nbfm", json!({ "ctcss_hz": 100.0 })),
            ("ham", json!({ "dcs_code": 28 })),
            ("ham", json!({ "dcs_code": 23.5 })),
            ("sstv", json!({ "demod": "am" })),
            ("sstv", json!({ "mode": "scottie9" })),
            ("nbfm", json!({ "demod": "fm" })),
            ("nbfm", json!(5)),
        ];
        for (mode, params) in bad {
            assert!(validate_mode_params(mode, &params).is_err(), "{mode} accepted {params}");
        }
    }

    #[test]
    fn accepts_good_settings() {
        let good = [
            ("nbfm", json!({})),
            ("nbfm", json!({ "squelch_db": -120, "deemphasis_us": 0 })),
            ("ham", json!({ "ctcss_hz": 254.1, "dcs_code": 754, "dcs_invert": 1 })),
            ("sstv", json!({ "demod": "LSB", "mode": "auto", "slant_ppm": -40 })),
            ("sstv", json!({ "mode": "scottiedx" })),
            ("adsb", json!({ "reference_lat": -33.9, "reference_lon": 151.2 })),
        ];
        for (mode, params) in good {
            validate_mode_params(mode, &params)
                .unwrap_or_else(|e| panic!("{mode} rejected {params}: {}", e.message));
        }
    }
}
