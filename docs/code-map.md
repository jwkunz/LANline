# Code map

A one-page orientation. For the pipeline and signal-processing details see
[`architecture.md`](architecture.md); for the wire protocols see the
[API guide](../book/src/api/basics.md) and [`beacon-protocol.md`](beacon-protocol.md).

## Repository layout

```
VERSION                 the project version (scripts/version.mjs keeps copies in step)

server/                 Cargo workspace
  lanline-server/       one SDR, one DSP pipeline (library + binary)
    build.rs              embeds client/web/dist into the binary
    src/
      main.rs             parse config, build AppState, spawn tasks, serve
      lib.rs              module list, reused by the hypervisor
      config.rs           every CLI flag / LANLINE_* variable
      state.rs model.rs   shared handles; serde types of the API
      catalog.rs          mode catalog, presets, base capabilities
      api/                axum router (mod.rs) + one file per endpoint group; webui.rs serves the client
      radio/              mod.rs: RadioManager and the pipeline threads; dsp.rs; audio_rec.rs
      adsb/ ais/ aprs/    demodulate -> frames -> tracker -> snapshot (+ TCP feed; aprs/tx.rs)
      apt/ sstv/          image decoders (sstv/encode.rs transmits)
      analysis/           FFT panadapter, waterfall, IQ recorder
      voice/              transcript buffers; stt.rs (Whisper), tts.rs (espeak-ng / Piper)
      media/              WebRTC engine (Opus, shared UDP port)
      audio/              Opus frame type, WAV writer
      registry.rs registry/soapy.rs   SoapySDR enumeration, selection, validation
      sessions.rs         session store and the token extractor
      net.rs mdns.rs discovery.rs tls.rs   addresses, mDNS, UDP beacon, certificates
      flight/ vessel/     internet lookups with a TTL cache
      error.rs util.rs
  hypervisor/           one server per SDR
    src/                  main.rs, supervisor.rs, alloc.rs, devices.rs, discovery.rs, config.rs
  scripts/              dev-env.sh, run-server.sh, run-fleet.sh, service files, samples

client/
  web/                  Vite + TypeScript
    src/                  main.ts (UI), api.ts, types.ts, audio.ts, per-mode helpers, style.css
    public/               bundled station / repeater / TLE data
    scripts/              fetch-*.mjs regenerate that data
  Android/              WebView wrapper, Kotlin beacon listener, fleet chooser

book/                   mdBook: src/ chapters, examples/ (Python + HTML), tools/ generators
docs/                   developer reference, build_notes/
scripts/                version.mjs, smoke-test.sh
```

Paths below are relative to `server/lanline-server/src/`.

## Request lifecycle

```
browser / Android WebView
      │  HTTP(S) on :8730
      ▼
api::router  ──►  api/*.rs handler  ──►  AppState (RadioManager, VoiceShared, flight/vessel, sessions)
                                             │
                     PATCH /radio ───────────┤ apply_patch: live retune/gain, or restart the pipeline
                     POST  /radio/start ─────┘
                                             ▼
                              rx-pipeline thread  (run_pipeline → run_sdr / run_adsb / …)
                                 │ SoapySDR read → DSP (dsp.rs) → demod audio
                                 ├─► Opus encode ──► media:: WebRTC ──► browser <audio>
                                 ├─► voice::stt_feed ──► Whisper worker ──► GET /radio/transcript
                                 ├─► adsb/ais/aprs trackers ──► GET /adsb/aircraft … ──► radar scope
                                 └─► analysis:: FFT ──► GET /analysis/spectrum ──► waterfall
```

Discovery runs alongside: `mdns.rs` answers `lanline.local` / `_lanline._tcp`,
and `discovery.rs` broadcasts a UDP beacon. The hypervisor adds a
`LANLINE-FLEET-BEACON` and a `/api/v1/fleet` index.

## Where a mode lives

| Mode | Pipeline fn (`radio/mod.rs`) | Decoder | Read API |
|---|---|---|---|
| `nbfm` `wbfm` `am` `frs` `ham` | `run_sdr` | `radio/dsp.rs` | WebRTC audio, `/radio/status` |
| `adsb` | `run_adsb` | `adsb/` | `/adsb/*` |
| `ais` | `run_ais` | `ais/` | `/ais/*` |
| `aprs` | `run_aprs` | `aprs/` | `/aprs/*` |
| `apt` | `run_apt` | `apt/` | `/apt/*` |
| `sstv` | `run_sstv` | `sstv/` | `/sstv/*` |
| `analysis` | `run_analysis` | `analysis/` | `/analysis/*` |
| `debug_tone` | `run_pipeline` (synthesized) | | WebRTC audio |

## Adding a receive mode

1. `catalog.rs`: register the mode id, defaults and capability.
2. `radio/mod.rs`: a `SourceKind` variant and a `run_<mode>` (or extend
   `run_sdr` if it is just another demodulator).
3. A module under `src/<mode>/` if it produces structured data, with its snapshot
   type.
4. `api/<mode>.rs` and a route in `api/mod.rs`.
5. `state.rs` `capabilities()` if it needs a runtime gate.
6. Web: a `<mode>.ts` helper, a `switchMode` branch, a panel in `main.ts`, an
   `api.ts` method and types.
7. Document it in `book/` (then run `book/tools/mode_tables.py`), the roadmap and
   `docs/build_notes/`.
