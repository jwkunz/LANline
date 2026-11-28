# Development history

The phases LANline was built in. Releases are described in [build_notes/](build_notes/).

| Phase | Scope | Status |
|------:|-------|:------:|
| 1a | Workspace, REST API + docs, discovery beacon, SoapySDR enumeration, web app shell | ✅ |
| 1b | Opus encoder + WebRTC; **Debug Mode** 440 Hz (A4) tone end-to-end in the browser | ✅ |
| 1c | Real NBFM receive of NOAA Weather Radio (162.4xx MHz); live retune + device-range validation over REST | ✅ |
| 1d | Live retune/gain without an audio gap, `noise_squelch` param, SNR metric, graceful shutdown, API contract tests | ✅ |
| 2a | Android WebView wrapper + native UDP beacon discovery (`window.LanlineNative`) | ✅ |
| 2b | Mode-selection wizard, wideband FM broadcast, nearest-station finders, seek | ✅ |
| 2c | Server serves the web client + fixed C2 port + mDNS (`lanline.local`) — zero-config browser | ✅ |
| 2d | ADS-B tracker mode (1090 MHz Mode S decode), radar scope, Beast feed | ✅ |
| 2e | AIS tracker mode (162 MHz GMSK/ITU-R M.1371 decode), AIVDM feed, shared scope | ✅ |
| 2f | AM receive mode (mediumwave/shortwave), station-picker wizard | ✅ |
| 2g | NOAA APT receive mode (137 MHz weather satellite image), canvas rendering | ✅ |
| 2h | FRS receive mode (462/467 MHz, 22-channel plan), channel-picker wizard | ✅ |
| 2i | Push-to-talk transmit (FRS only; FM modulator, half-duplex device switching, live mic-audio uplink over WebRTC, PTT protocol) — off by default (`--enable-tx`), personal-use only per FCC Part 95 | ✅ |
| 2j | Multi-radio device picker (HackRF / ADALM-Pluto), TLS with a self-signed cert, Receiver Analysis waterfall | ✅ |
| 2k | Amateur NBFM — band-plan-organized channel picker (6 m – 23 cm), simplex/calling, voluntary ARRL band-plan hints, CTCSS tone squelch + always-on tone identifier, regional repeater directory + manual entry | ✅ |
| 2l | Amateur transmit — hold-to-talk on simplex or through a repeater (input offset + encoded CTCSS uplink tone), `--enable-tx`-gated, Part 97, transmit audit log | ✅ |
| 2m | Server-side demod-audio recording — `POST /radio/record`, 48 kHz mono WAV, per-request start/stop + download, any audio mode | ✅ |
| 2n | Server-side channel scan — `POST /radio/scan`, sweeps a channel list / band range in the pipeline thread, parks on squelch-open with a hang time; Scan button in the web client for FRS / NWR / ham / broadcast | ✅ |
| 2o | Repeater directory coverage — hearham region matcher now reads spelled-out state names (83 → ~1460 FL), `HAM_REPEATER_CENTER` distance filter, paste-shorthand in the add form | ✅ |
| 2p | DCS (Digital Coded Squelch) — decode (134.4 bps Golay(23,12), transition-locked bit clock) + encode in the TX modulator, `dcs_code`/`dcs_invert`/`dcs_squelch` params, wizard picker | ✅ |
| 2q | APRS receive mode — 1200-baud AFSK/AX.25 decode (position / MIC-E / status / message), per-callsign station tracker on the shared radar scope, `GET /aprs/stations` + `/aprs/packets`, TNC2 TCP feed | ✅ |
| 2r | Concurrent radios — `lanline-hypervisor` runs one server per SDR (server split into lib + bin), collision-free port blocks + `serial=`-resolved devices + backoff supervision, aggregated discovery (`LANLINE-FLEET-BEACON`, `GET /api/v1/fleet`, per-child mDNS), native Android radio chooser | ✅ |
| 2s | APRS transmit — `POST /aprs/tx` (message / position / raw), half-duplex burst in `run_aprs` reusing the demod's modulator, `--enable-tx`-gated, local TNC echo + audit log; web `aprs` panel messaging card → two browser tabs = an APRS chat room between the fleet's two radios | ✅ |
| 2t | Voice ↔ text for the FM/AM modes (optional, feature `voice-text`) — `POST /radio/tx/say` speaks typed text on the air (espeak-ng / Piper), `GET /radio/transcript` transcribes received overs (pure-Rust Whisper via candle); web "Voice text" card in `frs`/`ham` | ✅ |
| 2u | Repeater directory is now nationwide (US, ~9k) and the web client sorts it by your location — same as the FM station list; the `FL`-only default is gone | ✅ |
| 2v | Flight lookup — tapping an ADS-B contact fetches tail number / type / owner / route from adsbdb.com via a server-side `GET /api/v1/adsb/flight/{icao}` proxy (TTL cache, cross-client de-dupe); the one internet-facing feature, on by default, `--flight-lookup false` to disable | ✅ |
| 2w | Vessel lookup — the same for AIS: tapping a ship fetches flag / tonnage / year built / dimensions / photo from vesselfinder.com via `GET /api/v1/ais/vessel/{mmsi}`; shares the `--flight-lookup` toggle | ✅ |
| 2x | NOAA Weather Radio speech-to-text — a "Weather text" panel in the `nbfm` web UI fills live, with `GET /radio/transcript.txt` download + `POST /radio/transcript/clear`; Android WebView gains a `DownloadListener` | ✅ |
| 2y | STT engine reworked for the continuous carriers — a 45 s rolling `AudioRing` fed a persistent 48→16 k resampler, the worker pulls overlapping ~26 s windows and `stitch`es the de-duplicated text, greedy decode gets a repetition-cycle guard + junk filter, empty windows retry once; fixes the mid-sentence chunk butchery (fragments / "$1.00" / 47 s loops) | ✅ |
| 2z | **SSTV** receive mode — pure-Rust decoder (`sstv/`): FM (2 m / ISS 145.800) or SSB (HF) demod → 1900 Hz subcarrier discriminator → VIS header (or a forced mode) → Robot 36 / Scottie 1·2·DX / Martin 1·2 / PD 120·180 line decode with slant correction, into an RGBA canvas (`GET /api/v1/sstv/image`); web panel with mode/demod pickers, band presets, and Save PNG | ✅ |
| 3a | **SSTV transmit** (`sstv/encode.rs`) — an uploaded image or a live webcam frame → SSTV audio → FM IQ streamed in `sstv_tx_burst` (mirrors `aprs_tx_burst`), `POST /api/v1/sstv/tx?mode=<key>`, `--enable-tx`-gated Part 97 FM; web `sstv` panel gains a "Transmit a picture" block (file upload + `getUserMedia` webcam), Android gains the `CAMERA` permission. The encoder ↔ decoder round trip is the unit test | ✅ |

