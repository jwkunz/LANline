# Architecture

New to the codebase? Start with [`code-map.md`](code-map.md) — a one-page
orientation to the repo layout and request lifecycle. This document is the
deep dive: the DSP pipeline, each mode's decoder, and the design write-ups.

## Overview

```
                                          ┌─────────────────────────────────────────────┐
   USB / IP                               │ lanline-server (Rust, tokio)                  │
 ┌──────────┐   IQ samples   ┌───────────┐│  ┌───────────┐   audio f32 48k   ┌─────────┐ │
 │  SDR     │───────────────▶│  Soapy    ││  │  DSP      │──────────────────▶│  Opus   │ │
 │ (HackRF/ │  Complex<i16>/ │  RX source│├─▶│  chain    │                   │ encoder │ │
 │  Pluto/  │  Complex<f32>  │           ││  │           │                   └────┬────┘ │
 │  RTL)    │                └───────────┘│  └───────────┘                        │      │
 └──────────┘                             │  debug_tone ─────────────────────────▶│      │
                                          │                            broadcast::channel│
                                          │                                       │      │
                                          │   ┌───────────────────────────────────┴────┐ │
                                          │   │ per-session WebRTC PeerConnection       │ │
                                          │   │  TrackLocalStaticSample (Opus)          │ │
                                          │   └───────────────┬────────────────────────┘ │
                                          │   axum REST (C2)  │  UDP beacon              │
                                          └───────┬───────────┼──────────┬──────────────┘
                                                  │ HTTP      │ SRTP/UDP │ UDP broadcast
                                                  ▼           ▼          ▼
                                          ┌───────────────────────────────────────────┐
                                          │ web client (Vite/TS)   ·  Android app      │
                                          └───────────────────────────────────────────┘
```

Three advertised ports:

| Port | Transport | Role |
|------|-----------|------|
| `c2` | TCP / HTTP | REST API + WebRTC signaling + the embedded web client at `/` |
| `audio_out` | UDP | WebRTC media (ICE host candidate) for the receive stream |
| `audio_in` | UDP | Reserved and unused (microphone audio arrives over the receive WebRTC connection) |
| `beast` | TCP | Beast binary Mode S feed (ADS-B); `0` when disabled |
| `ais_nmea` | TCP | AIVDM (NMEA 0183) marine AIS feed; `0` when disabled |
| `aprs` | TCP | TNC2 monitor-line APRS feed; `0` when disabled |

`c2` is **fixed** (default `8730`) so a bookmarked browser URL survives a
restart; `audio_out`/`audio_in` are random, chosen at startup. Pass `--c2-port 0`
for a random C2 port too. Under [`lanline-hypervisor`](hypervisor.md) every
one of these is instead a fixed `base + radio-index`, and the hypervisor adds a
`fleet` HTTP port (default `8720`, `GET /api/v1/fleet`).

Reaching the server:

- **Browser** — open `http://<host>:<c2>/` (served by the server, same origin,
  nothing to type) or `http://<mdns-name>.local:<c2>/` via the mDNS responder
  (`mdns.rs`, default name `lanline`, also publishes `_lanline._tcp`).
- **Android / CLI** — the UDP discovery beacon on a separate **fixed** port, see
  [beacon-protocol.md](beacon-protocol.md).

## Server module map

The file-by-file layout is in the [code map](code-map.md#repository-layout). The
server crate (`server/lanline-server`) is a library plus a thin binary, so that
the [hypervisor](hypervisor.md) can reuse its networking and discovery code.

## Data / task model

- **One SDR, one DSP pipeline.** `RadioManager` runs the pipeline on a
  dedicated blocking task (SoapySDR reads are blocking). FM modes produce 20 ms
  Opus frames onto a `broadcast::channel`; the `adsb`, `ais` and `aprs` modes
  instead feed their decoders and write a track table read over REST + a raw
  TCP feed (Beast / AIVDM / TNC2) — no audio path. `run_sdr`, `run_adsb`,
  `run_ais` and `run_aprs` are the pipeline bodies.
- **N sessions, N WebRTC peers, shared audio.** Each peer task holds a
  `broadcast::Receiver` and writes samples into its `TrackLocalStaticSample`.
  Slow/backpressured receivers drop frames (lag), they never stall the
  pipeline.
- **Config is the source of truth.** `PATCH /radio` validates against the live
  device capability snapshot, updates `RadioConfig`, and signals the pipeline
  to hot-apply or restart. `GET /radio` reflects config; `GET /radio/status`
  reflects the running pipeline.
- **Sessions** live in an in-memory `SessionStore` (`DashMap`/`Mutex<HashMap>`)
  with a background reaper task on a 5 s tick.

## Sample-rate handling

The device sample rate varies per radio and is chosen from
`device.rx.sample_rate_ranges_hz` (default: the lowest rate ≥ a mode-specific
minimum). The DSP chain:

1. integer FIR decimation by the largest factor that keeps the intermediate
   rate ≥ `channel_bw_hz` × 2 (typically to ~48–96 ksps region),
2. FM discriminator + de-emphasis + audio LPF at the intermediate rate,
3. a **rational resampler** (`L/M`) to hit exactly `audio.sample_rate_hz`
   (48 000) for the Opus encoder.

Examples: HackRF 2 000 000 → ÷40 → 50 000 → ×24/25 → 48 000; a NESDR at
1 024 000 → ÷16 → 64 000 → ×3/4 → 48 000.

## Mode notes

Development phases are listed in [roadmap.md](roadmap.md).

- **`adsb`**: 2 Msps PPM demodulation, Mode S CRC with one-bit repair, DF17/18
  decode, Compact Position Reporting, a per-ICAO track table and a Beast TCP
  feed.
- **`ais`**: two 9600-baud GMSK channels, HDLC, ITU-R M.1371 decode, a per-MMSI
  vessel table and an AIVDM TCP feed.
- **Flight and vessel lookup** (`flight/`, `vessel/`): server-side proxies for
  adsbdb.com and vesselfinder.com with a shared TTL cache. The only features that
  reach the internet; `--flight-lookup false` disables both. reqwest with rustls
  and ring (no OpenSSL or aws-lc).
- **`am`**: `dsp::AmChain`, a sibling of `FmChain` with an AGC'd envelope detector
  in place of the discriminator.
- **`apt`**: `apt/demod.rs` FM-demodulates, synchronously detects the 2400 Hz
  subcarrier, resamples to 4160 words per second and locks each line on Sync-A.
  The satellites it was written for were retired in 2025.
- **`frs`** and **`ham`**: `dsp::FmChain` with different defaults. The channel
  table, band plans and repeater handling live in the web client.
- **`aprs`**: 1200-baud Bell 202 AFSK, HDLC, AX.25 UI frames, APRS payload parse,
  a per-callsign station table and a TNC2 TCP feed.

### CTCSS tone squelch

`FmParams::ctcss_hz` (0 = off) attaches a `CtcssDetector` to `FmChain`. It
runs on the raw discriminator output (the amplitude-normalized instantaneous
frequency, so it's independent of RF gain and total deviation): a cheap
anti-alias low-pass, decimation to ~2 kHz, then a narrow RBJ band-pass
(`Biquad::bandpass`, Q ≈ 16) at the selected tone versus a ~230 Hz low-pass
"reference band" envelope. Presence = the band-pass envelope clears a small
absolute floor **and** is a solid fraction of the reference envelope; a
~200 ms confidence smoother with hysteresis (0.6 lock / 0.35 drop) turns
that into a stable `locked` bit, which is AND-ed into the squelch-open
decision the same way `noise_env` is. When CTCSS is active the recovered
audio also gets a ~300 Hz high-pass so the sub-audible tone isn't a rumble
under the voice. `ctcss_squelch: 0` keeps the detector running and reporting
(`dsp.ctcss_tone_hz`) but never gates — "monitor" mode.

Deliberately a single-tone *presence* check keyed to the tone the operator
selects, not a 50-tone decoder bank: a repeater publishes its required tone,
so that's the one you set. It won't reliably distinguish immediate CTCSS
neighbours (they're ~2–3 % apart and adult male voice fundamentals overlap
the low end), which is why the confidence smoother is slow and the band-pass
is as narrow as settling time allows.

For the *unknown*-tone case there's a separate always-on `CtcssScanner` on
narrowband FM (`channel_bw_hz ≤ 30 kHz`): the same anti-alias + decimation to
~2 kHz feeding a **bank of 50 block Goertzels**, one per standard tone, over
a Hann-windowed ~2 s window (~0.5 Hz bins — enough to separate neighbours).
It reports the peak bin as `dsp.ctcss_scan_hz` when it clears an absolute
floor and sits ≥ 6× the mean of the rest, else `null`. The ham wizard shows
it live ("On air: 103.5 Hz") with a one-tap **use it** that copies it into
`ctcss_hz` — this replaced a painfully slow client-side sweep (50 `ctcss_hz`
PATCHes, each rebuilding the chain). The scanner only *identifies*; the
hysteretic single-tone `CtcssDetector` still does the actual gating. `Chain`'s `Fm`/`Am` variants are both
`Box`ed now — `FmChain` grew past the point where an unboxed enum variant
tripped `clippy::large_enum_variant`.

### DCS (Digital Coded Squelch)

`dcs_code` (the 3 octal digits written in decimal — `23` → D023) is CTCSS's
digital sibling: a continuous 23-bit Golay(23,12) codeword looped at
134.4 bps, direct-FM'd sub-audibly onto the carrier. `golay23_encode` is a
~15-line LFSR (feedback taps `0x475`, the low 11 bits of the `0xC75`
generator); `dcs_codeword(code, invert)` builds the air word — 9 code bits +
the fixed `100` = a 12-bit data word, then 11 Golay parity, LSB-first,
optionally complemented for the "I" codes.

**Decode** (`DcsDecoder`): anti-alias LP → decimate to ~2.4 kHz → a slow DC
tracker + a ~240 Hz LP isolate the sub-audible band. Bit clock is
transition-locked — on every zero-crossing of the filtered signal the next
sample instant is pulled to mid-bit — and each recovered bit shifts a 23-bit
window that's compared (Hamming distance ≤ 3) against **all 23 cyclic
rotations** of the target codeword, both polarities (DCS repeats
continuously, so the frame aligns at any phase). A per-bit score with
hysteresis (ramp up over ~25 matches, down over ~8) becomes `locked` in
~0.2 s. Noise almost never forms a valid rotated codeword, so it can't hold
the score up. It confirms *this* code, like `CtcssDetector` — not a full
83-code scanner.

**Encode** (`TxModulator`): `SubAudibleTx` carries either a CTCSS tone or a
DCS code (mutually exclusive). The DCS path loops the 23-bit word at
134.4 bps with a ~1.5 ms bit-edge slew, summed onto the voice at the same
`SUB_TX_DEV_FRAC` (0.15) reserve.

`tx_modulator_dcs_round_trips_and_gates_squelch` runs the encoder's IQ back
through `FmChain`'s decoder: the matching code locks + passes the voice, a
different code (D754 vs D023) never locks and stays muted. The exact bit
layout follows the common hobbyist convention (op25/DSD-style); the
`dcs_invert` toggle is the escape hatch if a specific radio needs the other
polarity — the ham wizard's copy says so.

### Repeater directory

A third `ham` commit added a repeater picker. It's entirely client-side and
server-free (the server still only sees `mode: "ham"` + a `frequency_hz` +
`mode_params`): a **Simplex / Repeaters** toggle in the wizard swaps the
channel list for `client/web/src/ham.ts`'s `Repeater` records, filtered to the
current band and distance-sorted when a location is set. Tapping a repeater
tunes its **output** (the downlink — what you receive) and, if it transmits
a tone (`tsq_hz`), sets that as RX tone squelch; the **input** (`output_hz +
offset_hz`) and uplink `tone_hz` are stashed in `state.activeRepeater` for
the future TX path and shown in "Now playing". Manual repeaters live in
`localStorage` (`lanline.repeaters.manual`), merged ahead of the bundled
list; the add form pre-fills the offset from `conventionalOffsetHz()`.

The bundled list is `GET /repeaters.json` — `client/web/scripts/fetch-repeaters.mjs`
pulls [hearham.com](https://hearham.com)'s open API (one ~9 MB global JSON,
no key; RepeaterBook's export API now needs an account), keeps FM-analog
rows that aren't marked off-air and land in our VHF/UHF bands, dedupes a
machine listed twice to the more complete row, and writes a compact file.
`build.rs` + `webui.rs` embed it the same way as the FM/AM/NWR station DBs.

The committed bundle is **nationwide (US)** — every state + DC, ~9k FM
repeaters, ~1.6 MB, the same shape and size as `fm-stations.json`. The web
client (`main.ts::rebuildRepeaterList`) filters it to the current band,
distance-sorts against the operator's location, and shows the nearest ~60
(the operator's own manual rows always survive). So a repeater picker that
works anywhere in the US needs no rebuild — just set your location.

**Region matching** was the earlier coverage bug worth recording: hearham's
`city` string comes in two shapes — `"Town, FL USA"` *and* `"Town, Florida"`
— and the first cut only matched the trailing 2-letter code, so it silently
dropped ~95 % of a state. The matcher recognises both. `HAM_REPEATER_REGIONS`
takes a comma list of codes and `HAM_REPEATER_CENTER="lat,lon"` +
`HAM_REPEATER_RADIUS_MI` (default 150) filters by transmitter distance — both
just make a *smaller* bundle now that the default is the whole country.

The add-repeater form has a **paste box** (`ham::parseRepeaterShorthand`):
`146.94 - 100.0` or `442.100 +5 PL 131.8 W4ABC` — order-independent, a bare
`+`/`-` means the band's conventional offset, a signed magnitude ≥ 100 is
kHz else MHz, a bare 60–260 is a CTCSS tone, a callsign-shaped token is the
call. It fills the form fields (snapping the offset to the nearest preset)
for review before save.

### Server-side channel scan

Phase 2b's **seek** is client-driven — the browser PATCHes the frequency one
step at a time, waits, reads `/radio/status`, repeats. That's fine for a
single "find the next signal" but wasteful for continuous monitoring
(a PATCH + poll round-trip per channel). The **scan** (`POST /radio/scan`)
moves the loop into the pipeline thread, where a retune is a bare
`dev.set_frequency` and the squelch decision is the same `FmChain`
metric the live path already computes every block.

`run_sdr` gets a `PipelineCmd::Scan(Option<ScanConfig>)` and an
`Option<ScanRun>` local. **Sweeping:** dwell `dwell` (~150 ms — long enough
for the retune's `chain.on_retune()` reset to settle the noise envelope)
then check `squelch_open && rssi ≥ gate`: park if open, else `sdr_retune`
(shared with the `Retune` handler) to the next channel and reset the dwell
clock. **Parked:** audio flows normally; once the squelch has been closed
for `hang` (~2.5 s), advance and resume sweeping. A manual `Retune` (from a
`PATCH /radio` frequency change) cancels the scan — manual tune wins. Scan
progress and the parked channel ride in `Telemetry` → `RadioStatus.scan`
(with the live `frequency_hz`, since the config one is stale mid-scan).

Deliberately carrier/noise-squelch only for now: CTCSS-gated dwell would
need ~1.5 s per channel (the detector's lock time) versus the ~150 ms
sweep, so per-channel tone gating is a later refinement. The web client
builds the channel list from what it already has — the 22 FRS channels,
nearby NWR transmitters, a ham band's simplex + repeater outputs — or sends
a `{lo_hz, hi_hz, step_hz}` range for the broadcast bands.

### APRS receive (`aprs/`)

The fifth non-audio decode mode, alongside `adsb`/`ais`/`apt`/`analysis`.
It tunes 144.390 MHz as NBFM and recovers 1200-baud Bell 202 AFSK
(mark 1200 Hz, space 2200 Hz) → NRZI/HDLC → AX.25 UI frame → APRS payload →
a per-callsign station table on the shared radar scope. Same plumbing shape
as the others: a `SourceKind::Aprs(Box<AprsSdrParams>)` variant, a `run_aprs`
pipeline body, an `AprsShared` (`Arc<Mutex<Tracker>>` + a TNC2-line ring + a
`broadcast` feed) hung on `RadioManager`, `api/aprs.rs` handlers, and a TNC2
TCP fan-out (`feed.rs`, a structural copy of `ais/nmea.rs`).

`demod.rs` is self-contained and unit-tested against a synthesized packet
(`synth_packet` bit-stuffs + NRZI-encodes an `encode_ui` frame onto an FM
carrier, no radio needed). The chain: LO-offset NCO → decimating windowed-sinc
FIR to ~22 kHz (8 kHz cutoff — the earlier 5.5 kHz was too narrow for the FM
channel and smeared the 2200 Hz space tone) → polar FM discriminator → a
one-symbol **sliding-DFT tone correlator** (`ToneCorr`: ring-buffered
per-sample phasor products at 1200/2200 Hz, `soft = |mark| − |space|`) →
open-loop bit clock → NRZI decode → HDLC deframer → X.25 FCS
(`crate::ais::message::fcs_ok`, the same CRC-16/X.25 AIS uses).

Three things that cost real debugging time and are worth keeping in mind:

- **Non-coherent AFSK, not a bandpass envelope.** A pair of bandpass filters
  + envelope detectors rang and smeared across the preamble→data boundary.
  The one-symbol sliding-DFT correlator has exactly one symbol of memory, so
  its zero-crossing lands on the *centre* of each new symbol.
- **Open-loop bit clock.** APRS packets are short. A tracking loop (Gardner,
  or per-transition nudging) can walk off by a bit when the symbol rhythm
  changes from the steady preamble to random data. Instead: lock the clock
  phase on the *first data transition* (emit that sample straight away, since
  the correlator's zero-crossing is already the symbol centre) and free-run
  at exactly `sps` samples/symbol with no further correction.
- **Shared-flag HDLC + trailing-flag flush.** The deframer hunts an 8-bit
  window for `0x7E`; any flag both closes the current frame and opens the
  next, so back-to-back preamble flags work. The synth packet needs *five*
  trailing flags, not one: the FIR + correlator group delay hasn't flushed
  the last data bits when a single-flag input ends, which truncated the FCS
  by 2–3 symbols and failed every frame.

`AprsSdrParams` carries `reference` (receiver lat/lon for the range gate),
`max_range_km`, `trail_secs`, `forget_secs`. The tracker range-gates on a
haversine distance, keeps a short position trail per station, merges
comment/symbol/course/speed/altitude as packets arrive, and expires a
station after `forget_secs` of silence. Payload parse (`parse.rs`) covers
uncompressed and base-91 compressed position, MIC-E (latitude in the AX.25
destination field, longitude/course/speed/symbol in the info body), status,
and `:addressee:text` messages.

### APRS transmit (`aprs/tx.rs`)

`POST /api/v1/aprs/tx` (behind `--enable-tx`) sends one packet as a
half-duplex burst inside `run_aprs`: `PipelineCmd::AprsTx` → `aprs_tx_burst`
deactivates the RX stream, tunes the device straight to 144.390 MHz (no LO
offset, like voice `key_tx`), opens a TX stream, and writes the IQ from
`aprs::tx::modulate` — the exact inverse of the demod: FCS (CRC-16/X.25) →
LSB-first bit-stuffing → ~64 leading `0x7E` flags of TXDelay → NRZI →
Bell 202 AFSK → FM. Then it retunes and reactivates RX. `aprs::tx` also
builds the AX.25 UI frame (`encode_ui`, promoted out of the demod's
`#[cfg(test)]`) and the APRS payload: `message_info` (`:addr:text`),
`position_info` (`!DDMM.hhN/...`). The sender feeds its own frame back through
`AprsShared::record`, so it shows in its own packet ring / tracker / TNC2
feed (a real TNC echoes what it keys), and the API logs a `mode:"aprs"`
entry in the transmit audit with the TNC2 line.

Two radios under `lanline-hypervisor` can exchange packets on 144.390 — the
first use of the concurrent-radio work as a cross-radio link. The web `aprs`
panel has a messaging card (my-call / to-call, a text field, a chat log built
from the TNC2 ring); pointing two browser tabs at the two child servers is an
APRS chat room, each side driving its own radio.

### Voice ↔ text (`voice/`)

Optional, feature-gated (`tts` / `stt` / `voice-text`), off by default — the
standalone and soapy CI tiers don't build it.

**STT (`voice/stt.rs`, feature `stt`)** — pure-Rust Whisper via `candle`. One
worker thread; `run_sdr` calls `VoiceShared::stt_feed(&pcm, squelch_open,
rssi)` every audio frame (next to `audio_rec.write`). Two segmentation
strategies, picked by `RadioManager::start` (`set_continuous`):

- **PTT modes** (`frs` / `ham`): squelch-gated. Audio accumulates while the
  squelch is open; on close (0.3 s hang) or at 30 s the over is resampled
  48 k → 16 k and sent to the worker over an `mpsc` — one `TranscriptEntry`
  per over, with its own RSSI.
- **Continuous modes** (`nbfm` / `wbfm` / `am`): the carrier never drops the
  squelch. Frames are LPF'd + resampled to 16 k on ingest into a 45 s
  `AudioRing`. Between `mpsc` polls the worker pulls a window `[committed −
  5 s lead … head]`, capped at 26 s, transcribes it, and `stitch`es the text
  onto the running transcript — a ≥ 2-word run shared by the committed tail
  and the window head marks the re-read overlap, which is dropped. `committed`
  advances to `head − 2 s` (the guard is re-read next window). An empty decode
  rolls `committed` back once for a second pass with a shifted boundary; a
  window that clamps to 26 s because the decoder fell behind logs how much
  audio it skipped.

The decoder runs `whisper::audio::pcm_to_mel` (80-bin filterbank vendored as
`melfilters.bytes`; the result is trimmed to `2 * max_source_positions`
frames — `pcm_to_mel` over-pads), one encoder pass, and a greedy
no-timestamps decode (`.en` models) with a repetition-cycle guard;
`clean()` drops non-speech junk (bare stop-words, subtitle markup, prices,
low-diversity loops). The model is a local HF-layout dir (`--stt-model`;
`whisper-base.en` by default — ~4–7 s to decode a 26 s window on a stock CPU,
comfortably under real time. `whisper-small.en` reads section transitions
better but its ~17–34 s decode falls behind and starts dropping audio on a
plain CPU — reserve it for a GPU / BLAS-accelerated `candle` build). Text
lands in a 200-entry ring + broadcast, served at `GET /radio/transcript`;
`DspStatus.transcribing` flags a decode in flight.

**TTS (`voice/tts.rs`, feature `tts`)** — no Rust engine dep: it shells
`espeak-ng --stdout` (robotic formant synth, no model — fine for automated
radio) or, with `--tts-voice <model.onnx>`, the `piper` binary (`--output_raw`,
sample rate from the `.onnx.json`). Output is parsed (WAV or raw s16le),
`LinearResampler`d to 48 kHz, and handed to `RadioManager::say`, which prefills
the single `TxAudioSource` and sends a `PipelineCmd::Key` with
`max_secs = clip length` — `key_tx` drains it, silence-pads the tail and
auto-unkeys. The audit log gets a `say (<backend>): <text>` entry.

Web: a **"Voice text"** card in the `frs` / `ham` panels (each half shown per
`capabilities`) — a text field that transmits as speech, and a live transcript
log of received overs. No mic involved. The `nbfm` (NOAA Weather Radio) panel
gets a **"Weather text"** card instead: the running transcript as one flowing
block that fills during a session, a **Download** link
(`GET /radio/transcript.txt`) and a **Clear** button
(`POST /radio/transcript/clear`).

### AM and HackRF MF/LF sensitivity

The HackRF's front end has no dedicated preselection filtering or LNA below
~30 MHz, so mediumwave (0.53–1.7 MHz) sensitivity is notably worse than a
purpose-built AM/shortwave receiver — but it isn't unusable. Bench-verified: a
5 kW station ~6 mi away decoded cleanly at max gain (`AMP` 14 dB, `LNA` 40 dB,
`VGA` 62 dB) — real speech, correct band-limiting, >160 dB of quiet/loud
dynamic range in a `--dump-wav` capture, and station-to-station SNR that
tracked actual transmitter power/distance rather than sitting at a constant
floor (which would point to a self-generated spur instead of a real signal).
Expect it to favor nearby, higher-power stations; a random-wire antenna
tuned for AM will do much better than the stock 1090 MHz-ish whip.

### APT line-sync confidence metric

`apt::demod::find_sync` reports a `sync_quality` alongside every decoded scan
line — a matched-filter SNR: the peak Sync-A correlation over the search
window, normalized by `sqrt(SYNC_LEN) * stddev(words)` (the noise floor a
matched filter of that length would produce against uncorrelated content). A
real Sync-A pulse correlates *coherently* (score grows with `SYNC_LEN`);
noise or image content correlates only by chance (score grows with
`sqrt(SYNC_LEN)`), so the ratio is large and level-independent for a true
lock and stays near a small constant for everything else. Synthetic tests put
real signal around 6–10 and noise's steady-state ceiling around 3–4; live
HackRF capture at 137.1 MHz with no satellite overhead stayed in the same
1.2–2.7 noise range, correctly never claiming a lock. 5.0 is used as the
"locked" threshold (`radio::run_apt`'s `squelch_open`, and the two
`apt::demod` unit tests).

An earlier version normalized by the *mean of the correlation curve itself*
across the search window instead of the raw words' stddev. That failed:
offsets a few words from a true sync still overlap most of its
low-pass-filtered pulse and so also score moderately high, inflating the
mean and collapsing peak/mean to ~2.3 for *both* real signal and noise —
discovered when a live 137.1 MHz capture with no pass overhead (visually
confirmed as pure static once rendered) still reported `sync_quality: 1.68`
and read as "locked" against the then-current (much lower) threshold.
Computing the noise floor from the words directly, rather than from the
correlation curve, avoids that self-contamination.

### SSTV (`sstv/`)

A second raster mode alongside `apt`, but **audio-rate** and colour. The
`sstv` pipeline (`radio::run_sstv`, mirroring `run_apt`) feeds IQ to
`sstv::demod::SstvDemod`:

1. **RF demod.** FM (2 m / ISS 145.800 MHz) uses the same polar-discriminator
   front end as the voice modes; SSB (HF, `demod = usb|lsb`) shifts the
   suppressed carrier to DC with an NCO (± `bfo_offset_hz`), low-passes, and
   takes the real part. Output resampled to a 16 kHz audio working rate.
2. **Subcarrier discriminator.** The audio is mixed against a 1900 Hz
   reference, low-passed with a 31-tap FIR (kills the sum image so the phase
   estimate is clean — a 1-pole leaked too much), and differentiated to an
   instantaneous frequency per sample: 1500 Hz = black, 2300 Hz = white,
   1200 Hz = sync, 1900 Hz = the VIS leader idle tone.
3. **State machine.** A forward-scanning cursor classifies leader / start /
   other. `auto`: a ≥ 100 ms 1900 Hz leader latches `saw_leader`, then a
   ≥ 16 ms 1200 Hz start bit → read 8 VIS bits (30 ms each, 1100 = 1 /
   1300 = 0) + even parity → `sstv::modes::by_vis` selects the mode.
   `manual`: any solid 1200 Hz pulse starts a picture in the forced mode
   (for weak signals with no readable VIS — the ISS).
4. **Line decode.** Per transmit line: re-find the 1200 Hz sync leading edge
   in a ±12 ms window (slant / drift correction — the measured line period
   is an EMA that trims the pixel clock, plus a manual `slant_ppm`), then
   sample each component at the mode's pixel clock and convert to RGB.
   Scottie / Martin are sequential RGB (with Scottie's oddball
   between-blue-and-red sync taken as the line boundary → R,G,B); Robot 36
   and the PD family are YCrCb (`ycc_row`). A Robot 36
   line's separator tone says whether its colour scan is R-Y or B-Y; the pair of
   lines shares both. Mode timings follow the Barber (N7CXI) specification and a
   test holds `sstv::modes` to it.

Output is `sstv::Image` — an RGBA canvas that resizes on a mode change and
clears on each frame's first row — encoded as `[u32 w][u32 h][RGBA]` at
`GET /api/v1/sstv/image` (+ `/sstv/status`), rendered straight into a
`<canvas>` `ImageData` in the web client. No FEC, no image crate.

**Transmit** (`sstv::encode`, `--enable-tx`-gated, FM only). `encode(rgb,
mode)` is the inverse of the decoder: a phase-continuous oscillator emits the
VIS header then, per line, sync + porch + each component as `width` tones of
`mode.pixel` seconds at `1500 + level·800` Hz, with a running sample-accurate
time target so per-tone rounding never accumulates. `fm_iq_chunk` upsamples
that 48 kHz audio and FM-modulates it to IQ, phase-continuous across calls.
`POST /api/v1/sstv/tx` → `RadioManager::sstv_tx` → `PipelineCmd::SstvTx` →
`sstv_tx_burst` inside `run_sstv` (mirrors `aprs_tx_burst`): deactivate RX,
key the dial frequency straight, stream the modulated picture in ~0.25 s
slabs (abortable via `stop`, capped at `sstv::encode::MAX_TX_SECS`), flush, retune and
reactivate RX. The encoder ↔ decoder round trip is the primary unit test
(`sstv::encode::tests`). Analog **television** (composite video) is a
separate, wideband effort (planned).

### FRS and the transmit question

FRS (Family Radio Service) is 22 fixed UHF channels — 462.5625–462.7125 MHz
(channels 1–7, shared with GMRS, ≤2 W), 467.5625–467.7125 MHz (channels 8–14,
FRS-exclusive, simplex only, ≤0.5 W), and 462.5500–462.7250 MHz (channels
15–22, interstitial, shared with GMRS, ≤2 W) — all narrowband FM (≤2.5 kHz
deviation, 12.5 kHz channel spacing). `client/web/src/frs.ts` hardcodes this table
directly (it's a fixed FCC Part 95 channel plan, not something that changes
or needs fetching); receive uses it exactly like `nbfm`, just retuning
`FmChain` to each channel's frequency.

There's no privacy-code (CTCSS/DCS tone squelch) matching yet — the receiver
demodulates and passes through everything on a channel regardless of tone.
That's arguably the more useful behavior for a monitor/scanner tool anyway
(privacy codes only quiet a *transmitting* radio's speaker for
non-matching traffic; they were never a privacy mechanism against a receiver
built to listen to everything), but it does mean this won't yet mimic a
consumer FRS handset's tone-based squelching if that's ever wanted.

**The regulatory reality, stated plainly and unconditionally:** FRS is a
Part 95 certified-equipment service — a general-purpose SDR like a HackRF
is not type-accepted for FRS transmission, so keying up on an FRS frequency
with one isn't compliant with FCC rules regardless of power level or
intent. That's true of everything below. It's built anyway, at the
explicit, informed request of this project's owner for personal,
non-distributed use on their own equipment — not something this codebase
decides for anyone else. Transmit is off by default (`--enable-tx`) and
requires deliberate opt-in.

#### Push-to-talk transmit

`frs` and `ham` are the `tx_capable: true` modes. `POST /api/v1/radio/tx/key`
(see [the API guide](../book/src/api/transmit.md#push-to-talk-voice)) begins a
transmission; `POST /api/v1/radio/tx/unkey` ends it early (a hard 10s
server-side cap ends it regardless, so a lost `unkey` request can't leave
the transmitter keyed indefinitely). Both are gated behind `--enable-tx` +
`frs`/`ham` mode + a tx-capable device + the radio already running, checked
in that order so the server-policy gate always answers first regardless of
anything else. `ham` adds a repeater offset + CTCSS uplink tone — see
[Amateur transmit](#amateur-transmit-repeater--simplex) below.

**Half-duplex hand-off.** HackRF (like most low-cost SDRs) can't RX and TX
at once — confirmed directly against this project's own unit
(`SoapySDRUtil --probe`: "Full-duplex: NO" on both channels). `radio::key_tx`
owns the full hand-off inside the same pipeline thread that already owns
the device: deactivate the RX stream, retune straight to the TX frequency
(no LO-offset digital mixing on the way out, unlike RX — there's no DC-spike
concern to dodge when transmitting), open and activate a TX stream, run
until unkeyed/timed out/stopped, deactivate TX, retune back and reactivate
RX. The caller (`run_sdr`) handles the "resume RX" half; `key_tx` handles
everything from "stop RX" through "stop TX".

**Live mic audio.** The uplink rides the *same* WebRTC connection the
receive audio already uses (see
[Live audio](../book/src/api/audio.md)) — when
FRS's PTT wizard has a mic stream, `client/web/src/audio.ts` adds it as an
outgoing track via `RTCPeerConnection.addTrack`, which negotiates the
connection bidirectionally by default; nothing else has to know or care
that direction was negotiated one way or the other. Server-side,
`media::WebrtcEngine`'s `on_track` handler decodes the incoming Opus RTP
packets (an RTP payload *is* one Opus frame — no NALU-style depacketization
needed) into PCM and pushes it into `radio::TxAudioSource`, a small global
ring buffer (only one physical radio exists, so only one transmission can
be live regardless of how many sessions are connected). `key_tx` pulls from
it every iteration, silence-padded on underrun so a network/decode hiccup
never stalls the TX loop, and feeds a `dsp::TxModulator` — a persistent
phase accumulator wrapped around the same `LinearResampler` the RX side
uses (just upsampling 48kHz→device-rate instead of decimating the other
way) — which frequency-modulates it onto a baseband carrier. `TxModulator`
is unit-tested by round-tripping ragged, irregularly-sized audio chunks
(mimicking live Opus frame arrival, not one tidy buffer) back through
`FmChain` and confirming the recovered tone survives.

**A real bug this surfaced, worth recording:** the first end-to-end test
showed the RF path working (clean keying, correct deviation on receive) but
no audio coming through — `micStream` was simply never `null`-checked into
existence in some real usage flows. The mic is acquired lazily, inside
`startAudio()`, which several call sites only invoke when
`state.audioState === "idle"` — but `AudioSession.start()` silently no-ops
if a peer connection already exists, and pressing "Start radio" (as
opposed to "Play", or an automatic connect-time autostart) never calls
`startAudio()` at all. So a real session could reach PTT with a
`RadioConfig` in `frs` mode, running, connected — and still never have
asked for a microphone. Fixed with `ensureMicAttached()`, called at the top
of `pttDown()` itself: if there's no mic yet, acquire one, and if a
(recvonly) peer connection is already up, tear it down and rebuild it with
the mic attached — a brief RX audio blip, but only the first time PTT is
used in a session. The lesson: a feature gated behind "was some *other*
code path called first" needs to also make itself work when that path
wasn't taken, not just document that it should have been.

**Two more, found the same way — live, against real hardware, after the code
"should have worked":**

- *Transmit ignored channel changes.* `run_sdr` takes its `SdrParams` by
  value and immutably; the live-retune command (`PipelineCmd::Retune`) moved
  the hardware but nothing recorded the new frequency, so `key_tx` — and the
  RX-restore after a key — both read the stale start-of-pipeline frequency.
  PTT on channel 5 transmitted on channel 1, and keying anywhere snapped RX
  back to channel 1. Fixed by tracking the live frequency in a mutable local
  in `run_sdr`, updated on every `Retune` and passed explicitly into
  `key_tx`. This was invisible before PTT existed (nothing read the value
  back) and only bites a mode with both a channel picker and transmit.

- *Android WebView needs `MODIFY_AUDIO_SETTINGS`, not just `RECORD_AUDIO`.*
  Chromium's `AudioManagerAndroid` refuses to open a capture device without
  *both* permissions ("Requires MODIFY_AUDIO_SETTINGS and RECORD_AUDIO. No
  audio device will be available for recording"), so `getUserMedia` rejected,
  `acquireMicIfNeeded()` returned `null`, and PTT keyed up transmitting
  silence — with no user-visible error. It "worked" when tested in a
  standalone browser because full Chrome ships that permission itself.
  `MODIFY_AUDIO_SETTINGS` is a normal (install-time, no-prompt) permission;
  it's now in `client/Android`'s manifest alongside `RECORD_AUDIO`.

**Deviation and mic gain, live-tuned.** The catalog ships `deviation_hz: 4000`
/ `channel_bw_hz: 14000` for `frs` — wider than FRS's Part 95 narrowband mask
(2.5 kHz / 12.5 kHz). The legally-narrowband defaults were the first thing
tried; on receive, a real handheld's transmission sounded weak and
under-modulated at 2500 Hz, and 4000/14000 sounded correct. This shifts
FRS's occupied bandwidth slightly past its nominal 12.5 kHz channel
spacing — a real, known tradeoff (adjacent-channel splatter in a dense RF
environment), acceptable for a personal unit talking to one specific
handheld in relative isolation, and easy to dial back down via
`mode_params` if that ever matters.

Deviation alone wasn't enough on transmit: getUserMedia PCM (especially from
the Android WebView) comes in far below full scale, so even at 4000 Hz peak
deviation the *actual* swing on quiet mic audio was a few hundred Hz and the
far radio was barely audible. `tx_mic_gain` (a `frs` mode param, default
`2.5`) is a plain linear multiplier applied to the decoded PCM in `key_tx`
before it reaches `TxModulator`, then hard-clamped to ±1.0 so peak deviation
stays capped at `deviation_hz` no matter how hot the gain. It was dialled in
by ear against a handheld — 6× clipped and sounded harsh, 1× was the
original "too quiet", 2.5× sat right. Both `deviation_hz` and `tx_mic_gain`
are read fresh at each key-up, so `PATCH /api/v1/radio` retunes the transmit
audio without restarting anything.

No privacy-code tone gets added to a `frs` transmission (same reasoning as
its receive side). `ham` transmit *does* encode CTCSS — see below.

#### Amateur transmit (repeater + simplex)

`ham` is `tx_capable: true` too, and the regulatory footing is different: FCC
Part 97 explicitly permits homebrew and experimental equipment operated
under an amateur licence, and this project's owner holds Amateur Extra
(KZ4AZ) and is the control operator. It's still behind `--enable-tx` and a
tx-capable device, and `POST /api/v1/radio/tx/key` now accepts two extra
body fields for `ham`:

- `offset_hz` — the repeater split. `key_tx` already retunes straight to a TX
  frequency; for a repeater it's `RX frequency + offset_hz` (e.g. −600 kHz on
  2 m, ±5 MHz on 70 cm), restored to the RX LO on unkey like any other key.
  0 = simplex.
- `tone_hz` — the CTCSS **uplink** tone the repeater needs to hear. Encoded
  in `dsp::TxModulator`: a sub-audible sine summed onto the mic audio at a
  fixed `CTCSS_TX_DEV_FRAC` (0.15) of full deviation, with the voice scaled
  down by the same fraction so peak deviation still can't exceed
  `deviation_hz`. `tx_modulator_encodes_ctcss` round-trips it back through
  `FmChain` and confirms the far end both recovers the voice and can
  tone-squelch on the encoded PL.

The web client fills `offset_hz` + the uplink (`tone_hz` CTCSS or
`dcs_code`/`dcs_invert` DCS) from `state.activeRepeater` when a repeater is
selected, else from the wizard's own sub-audible squelch controls — so
keying is one hold of the same PTT button FRS uses; the "Now playing" card
shows the actual TX frequency and what's being encoded. `ham` also has its
own `tx_mic_gain` (default 2.5, same meaning as `frs`'s). DCS encode +
decode landed together — see [DCS](#dcs-digital-coded-squelch).

**Transmit audit log.** Every `tx/key` (any mode) appends to a bounded
in-memory ring (`RadioManager`'s `TxAudit`, ~200 entries) — client name,
mode, actual TX frequency, offset, encoded tone, gain, keyed-at; `tx/unkey`
closes the matching open entry with a release time and duration. Served
newest-first at `GET /api/v1/radio/tx/log` and shown as a collapsible list
under the PTT button. An auto-release at the 10 s cap leaves `released_at`
null (the API layer, where the audit lives, never sees it) — read as "held
to the cap or the client vanished". Not persisted across a restart. This is
deliberately just a log, not an authorization gate: `--enable-tx` is already
an explicit operator opt-in and this is a single-operator box; a per-session
TX-arm step was considered and left out as friction without a matching
threat.

### TLS and the secure-context problem

`getUserMedia` (the push-to-talk mic) and `navigator.geolocation` (the
"📍 My location" button) are gated by browsers to a **secure context** —
`https://`, or `http://localhost` / `http://127.0.0.1`. Served over plain
HTTP from a LAN address, both silently do nothing: no prompt, no error the
UI can show. `--tls` makes the C2 port HTTPS so an off-box browser gets a
secure context.

`tls.rs` produces the cert. With `--tls-cert`/`--tls-key` it just reads
those PEM files (for a `mkcert`-issued cert your devices already trust).
Otherwise it self-signs with `rcgen` (ECDSA P-256, ~397-day validity), SANs
= `localhost`, `<mdns-name>.local`, `127.0.0.1`, `::1`, and every
non-loopback **IPv4** from `if-addrs` (global IPv6 is skipped — rotating
privacy addresses would just bloat the cert). The pair is cached under a
per-user state dir (`--tls-dir` to override) so the cert — and therefore the
browser's "proceed anyway" exception, which is keyed to the exact cert —
survives restarts. Regenerated only if the cache is missing or >300 days
old. The SHA-256 fingerprint is logged at startup so you can match it
against what the browser shows.

Serving switches from `axum::serve` to `axum-server`
(`from_tcp_rustls` + a `Handle` for graceful shutdown) on the `--tls` path;
the plain-HTTP path is unchanged. `axum-server`'s `tls-rustls-no-provider`
feature plus an explicit `rustls/ring` provider keeps `aws-lc-rs` (and its
CMake/NASM build) out of the tree — `ring` is already here via `webrtc`.

The scheme is threaded into everything that emits a URL: the startup log,
the mDNS advertisement and its `scheme` TXT key, the discovery beacon's
`scheme` field and `c2_base_url`, and `GET /api/v1/server`'s `scheme`. The
web client picks it up for free — it derives its API base from
`location.protocol`/`location.host` when served by the server, and a typed
host inherits the page's scheme. The Android WebView adds an
`onReceivedSslError` that accepts a bad cert only from a private/link-local
address or a `*.local` name (the only things this app ever connects to),
rejecting anything routable.

### Switching between radios (one at a time)

Device enumeration, probing and selection (`registry.rs` + `registry::soapy`)
have always been driver-agnostic — `SoapySDRDevice_enumerate("")` then, per
device, `listGains` / `getGainRange` / `getSampleRateRange` /
`getBandwidthRange` / `listAntennas` / `hasDCOffsetMode` / … into the
`DeviceInfo.rx` capability model. So a second radio needed no server code:
attach an ADALM-Pluto alongside the HackRF and both show up in
`GET /api/v1/devices`; `PUT /api/v1/device` opens the chosen one (its
`soapy_args` carries whatever the driver needs — e.g. `uri=usb:1.21.5` for
the Pluto over USB).

What `PUT /device` gained: it now clears the device-specific tuner fields
(antenna name, gain elements, overall gain, bandwidth) and re-clamps the
sample rate into the new device's range, so the config can't carry a
HackRF's `TX/RX` antenna or `LNA/AMP/VGA` element names into a Pluto (one
`PGA`, `A_BALANCED`). The web client adds a **Radio** picker in the Server
card (only when >1 non-`audio` device is present), greys out modes whose
home frequency is outside the selected device's `frequency_ranges_hz` (AM's
520 kHz vs the Pluto's 70 MHz floor), and its `pickSampleRate` now handles a
*continuous* rate range (Pluto: 65 kHz–61 MHz — use the wanted rate as-is)
as well as a discrete set (HackRF: 1–20 Msps in 1 MHz steps).

### Concurrent radios — the hypervisor

Running **both** radios at once is a separate binary, not a mode of the
server. `lanline-server`'s whole spine is "one SDR, one DSP pipeline, one
telemetry, one audio fan-out" — threading a slot index through
`RadioManager`, the route tree, the decode feeds, the WebRTC engine and the
web state to make it *N* was a large, invasive change fighting that spine.
Instead: keep the server exactly as it is and add `lanline-hypervisor`, which
spawns one server process per radio and aggregates their discovery. Each
radio stays a fully independent server — the clean base for a later
cross-radio link or TDOA feature (they would coordinate over REST, not shared
memory). Full reference: [hypervisor.md](hypervisor.md).

To let the hypervisor reuse the server's non-pipeline pieces (`net` port
allocation, `mdns`, the beacon payload shape) the crate is now a **library +
binary**: `lanline-server/src/lib.rs` is the `pub mod` list, `src/main.rs` is the
`async fn main` shim, and `hypervisor/` depends on `lanline_server` as a lib.
Two small additions to the server itself: `--instance-label` (a human name for
the radio, echoed in `GET /api/v1/server` and the beacon) and `--server-id`
(pin the identity so a supervised restart keeps the same `server_id` and
clients don't see it flap).

The hypervisor gives each child a `base + index` port block (bind-checked up
front), a private `--iq-dir` / `--tls-dir`, and — with the `soapy` feature —
a `serial=`-qualified `--device` string resolved from a one-shot
`soapysdr::enumerate`, refusing two radios that land on the same unit. It
supervises with exponential-backoff restart, forwards `SIGINT` on shutdown,
and emits discovery for the whole group: one ordinary `LANLINE-BEACON` per
child (existing clients see N servers, unchanged), one `LANLINE-FLEET-BEACON`
describing the group, per-child mDNS, and `GET /api/v1/fleet` on port 8720.

### Radio options panel

`client/web/src/radio-options.ts` is a modal (⚙ in "Now playing") over the raw
SoapySDR tuner knobs — PPM correction, per-element gain sliders, analog
bandwidth, sample rate, antenna, DC-offset mode, and free-form
`device_settings` key/values. It reads the selected device's real ranges
from `GET /api/v1/device` (`registry::probe` — `listGains` + each
`getGainElementRange`, `getBandwidthRange`, `getSampleRateRange`,
`listAntennas`, `hasDCOffsetMode`, …) and PATCHes `/api/v1/radio` with only
the controls the user actually touched.

Most of this already worked — `PATCH /radio` has always accepted the full
`tuner` object and `apply_patch` hot-applied frequency and gain. Two gaps got
filled for the panel to be honest: `run_sdr` now actually calls
`setBandwidth` (and `setDCOffsetMode` in both states, not just "on"), and
`apply_patch` bounces the pipeline for `bandwidth_hz` / `freq_correction_ppm`
/ `dc_offset_correction` / `device_settings` changes — they're applied only
at stream open, so a live edit needs a restart. The genuinely sweepable
knobs (frequency, gain) still go live with no gap.

Not done: `device.rx.setting_info` is still empty — enumerating a driver's
settings with their types/ranges/descriptions needs a raw
`SoapySDRDevice_getSettingInfo` call the `soapysdr` crate doesn't expose, so
the panel offers `device_settings` as free-text key/value rows for now.
IQ-balance mode is read (`has_iq_balance_mode`) but not written — the crate
only exposes `setIQBalance(complex)`, not the automatic-mode toggle.

### Receiver Analysis

The `analysis` mode (`radio::run_analysis` → `analysis::AnalysisShared`) is a
spectrum analyser, not a receiver: no demod, no audio. It reads raw IQ,
runs 50 %-overlapped windowed FFTs (`rustfft`, planned once per FFT size),
converts to dBFS power and `fftshift`s so DC sits centre, then EMA-averages
into the panadapter trace and pushes a fresh instantaneous row into a
2000-deep ring — rate-limited to `frame_rate_hz` regardless of block size.

`GET /api/v1/analysis/spectrum` serves that as a compact binary frame (magic
`LWF1`): the f32 averaged spectrum plus any waterfall rows produced since the
client's `seq` cursor, the rows quantised to `u8` over a *fixed wide* dB
window (−150…+10 dBFS). The client (`client/web/src/analysis.ts`, `AnalysisView`)
maps `u8` → colour over its *own* visible floor/ceiling, so dragging the
dynamic range or swapping colour map is instant and local — as in GQRX. It
keeps an offscreen waterfall bitmap it scrolls and blits (never redrawing
history), and layers on wheel- and pinch-zoom / drag-pan of the frequency
axis (interpolated past FFT resolution), an explicit centre-frequency box
plus click-to-retune-centre, a max-hold trace, dB grid, frequency ticks, a
time axis (from the *measured* row rate, not the requested one), and a hover
readout. FFT size / window /
frame rate are `mode_params` — changing them bounces the pipeline (planner
rebuild), which the poll loop notices via a `seq` reset and resyncs.

**IQ recording.** `POST /api/v1/analysis/record` tees the IQ block, as it's
read, into `analysis::iq_wav::IqRecorder` — a 2-channel int16 RIFF/WAVE
(interleaved I, Q at the device rate; the de-facto SDR IQ format). The header
size fields are backpatched on close, so a crash leaves a recoverable file.
A hard `max_secs` cap (default 60, ~0.5 GB max at the ceiling) auto-stops it;
`GET /api/v1/analysis/recording` streams the finished file off disk (via
`tokio_util::io::ReaderStream`, never buffered) as an attachment.

**Demod-audio recording** is the same idea one level down the chain, for the
audio modes: `radio::audio_rec::AudioRecorder` (owned by `RadioManager`,
shared with the pipeline thread) captures the 48 kHz mono PCM frames — the
exact bytes fed to the Opus encoder and `--dump-wav` — into a mono int16 WAV
via the same `WavDump` writer. `POST /api/v1/radio/record` start/stops it;
`run_synth`/`run_sdr` call `audio_rec.write(&pcm)` every 20 ms frame, and it
auto-stops at `max_secs` or when `RadioManager::stop()` runs (which every
pipeline bounce goes through), so a finished, header-patched file always
survives a mode switch. `RadioStatus.recording` carries `{active, last}` so
the web client's Record button needs no extra polling.
`GET /api/v1/radio/recording` streams the last finished file. Both recorders
write to `--iq-dir` (default cwd).

### HackRF frequency calibration

`tuner.freq_correction_ppm` (in the radio config since phase 1, but never
actually wired to hardware until this was chased down) corrects a device's
crystal error in software: every tuned frequency, on every mode, is
multiplied by `(1 + ppm/1e6)` (`radio::apply_ppm`) before being handed to
SoapySDR. This works on any device — it doesn't depend on
`device.rx.has_frequency_correction` (a SoapySDR "CORR" tunable component,
which HackRF's driver doesn't implement; that's presumably why this field
was left unwired originally). Set it once at startup (`--freq-correction-
ppm`, `LANLINE_FREQ_CORRECTION_PPM`) or live via `PATCH /radio`'s
`tuner.freq_correction_ppm`; `0` (default) applies no correction.

This was found and fixed the hard way: a live FRS bench test (real HackRF,
real handheld, channel 1) reported a keyed carrier and a clean, non-clipped
signal chain, yet no intelligible audio came through — just what sounded
like a steady tone. Inspecting the raw pre-Opus samples (`--dump-wav`)
showed why: the discriminator output was sitting at a **steady ~‑0.82** (on
a ±1.0 scale) the entire time, nowhere near the expected near-zero average
for a real voice signal, with only a small ripple riding on top of that huge
bias. A persistent, non-oscillating discriminator bias like that means the
receiver's effective center frequency doesn't match the real carrier — at
the `deviation_hz` in use for this test (5000, widened from the shipped
default to make the bias easy to read), `bias × deviation_hz` gives the
actual offset: **≈‑4.1 kHz**, or ≈‑8.9 ppm at 462.5625 MHz. Retuning ‑4.1 kHz
lower dropped that bias to ≈0.02 and the level immediately started showing
real dynamic range (long quiet stretches, sharp louder excursions) — the
shape of actual speech, not a stuck rail.

A HackRF's stock TCXO commonly drifts by a few to a few tens of ppm — this
±8.9 ppm on the bench unit here is unremarkable as these things go. It was
invisible on every mode built before FRS (137–166 MHz, ±5–75 kHz deviation)
because a few kHz of absolute error is negligible against that much margin;
FRS's tight ±2.5–5 kHz window was the first to actually expose it. Any UHF
narrowband mode — FRS today, GMRS or a PTT transmit path later — inherits
the same exposure and the same fix.

**To determine your own device's ppm**, without needing a signal generator:
tune to *any* frequency you can reliably get a clean, on-frequency carrier
on (a nearby FM broadcast station, a NOAA weather radio transmitter, or —
as here — someone else's handheld on a known channel), widen `deviation_hz`
well beyond what should be needed so the discriminator can't saturate, hold
a steady key-up, and look at the mean of the raw samples (`--dump-wav`) or
`ChainMetrics`. A steady non-zero bias `b` (on the chain's ±1.0 scale) at
that `deviation_hz` setting means an offset of `b × deviation_hz` Hz;
convert to ppm by dividing by the tuned frequency and multiplying by 1e6.
The sign of `freq_correction_ppm` to apply isn't worth deriving from first
principles (it depends on the NCO/mixing convention) — just try it, and
flip the sign if the bias grows instead of shrinking on the next capture.
