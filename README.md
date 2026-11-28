# LANline

LAN-native software-defined radio. A Rust server owns an SDR and puts it on your network: point a web browser or the Android app at it to listen, watch aircraft and ships, see a live waterfall and, if you are licensed and enable it, transmit. Everything is also available through a REST API.

## Get it

| Where | What |
|-------|------|
| **[The LANline Book](https://jwkunz.github.io/LANline/)** | Installation guides, the API with examples, and a radio primer |
| **[Releases](https://github.com/jwkunz/LANline/releases)** | Server builds for Linux, Windows and macOS, and `lanline-vX.Y.Z-android.apk`, the Android app |

Each system has two server downloads:

| Download | Uses a real radio | Needs installed first |
|----------|:-----------------:|-----------------------|
| `…-demo` | no (run with `--debug-tone`) | nothing |
| `…-radio` | yes | SoapySDR and your radio's plugin ([Linux](https://jwkunz.github.io/LANline/getting-started/install-linux.html), [Windows](https://jwkunz.github.io/LANline/getting-started/install-windows.html), [macOS](https://jwkunz.github.io/LANline/getting-started/install-macos.html)) |

Linux builds need x86-64 and glibc 2.35 or newer; macOS builds need Apple Silicon.

## Features

- **Listen:** NOAA Weather Radio, FM and AM broadcast, FRS, and amateur FM with a repeater directory, CTCSS and DCS.
- **Track:** aircraft (ADS-B), ships (AIS) and APRS stations on a radar display, with Beast, AIVDM and TNC2 network feeds.
- **Pictures:** slow-scan TV, and decoding of the NOAA APT satellite format (the satellites that sent it were retired in 2025).
- **Analyse:** spectrum and waterfall, IQ and audio recording, channel scanning.
- **Transmit:** push-to-talk, APRS packets and SSTV pictures. Off unless started with `--enable-tx`.
- **Optional:** speech-to-text and text-to-speech (`voice-text` build feature).
- **Network:** zero-setup discovery (`lanline.local`), HTTPS, and a hypervisor that runs several radios at once.

HackRF One is tested for receive and transmit, ADALM-Pluto for receive. Real-radio testing has been on Linux.

## Repository layout

```
VERSION                  the one place the project version lives
client/
  web/                     the web client (Vite + TypeScript), embedded in the server and the app
    src/  public/            UI source; bundled station, repeater and satellite data
    scripts/                 fetch-*.mjs, which regenerate that data
  Android/                 Gradle project: a WebView app with native server discovery
server/                  Cargo workspace
  lanline-server/          SDR, signal processing, REST API, WebRTC audio, discovery
  hypervisor/              runs one server per radio
  scripts/                 run and environment scripts, service files, sample settings
book/                    The LANline Book (mdBook), with runnable API examples
docs/                    developer reference and build notes per version
scripts/                 version.mjs, smoke-test.sh
.github/workflows/       ci.yml (tests, builds, releases) and pages.yml (book deploy)
```

## How it fits together

1. Vite builds `client/web/` into a single self-contained `index.html`.
2. That bundle is:
   - compiled into `lanline-server`, which serves it on port 8730,
   - copied by Gradle into the Android app.
3. `lanline-server` reads samples from the radio through SoapySDR, demodulates them, and serves audio over WebRTC and data over REST.
4. `lanline-hypervisor` starts one server per radio and advertises them together.

The [code map](docs/code-map.md) and [architecture notes](docs/architecture.md) go further.

## Building locally

**Web.** Needs Node 20 or newer.

```bash
cd client/web
npm ci
npm run build                      # dist/index.html
npm run dev                        # live reload at http://localhost:5173
```

**Server.** Needs Rust, `pkg-config`, libopus, and for real radios SoapySDR and `libclang`. Build the web client first, or the server serves a placeholder page.

```bash
cd server
cargo test --no-default-features   # no radio libraries needed
cargo run --release --no-default-features -p lanline-server -- --debug-tone
```

With [radioconda](https://github.com/ryanvolz/radioconda) in `~/radioconda` (Linux), the scripts set up SoapySDR, build and run:

```bash
server/scripts/run-server.sh                     # HTTPS, first radio found
server/scripts/run-server.sh --debug-tone        # no radio
server/scripts/run-fleet.sh --config server/scripts/fleet.toml
```

Per-machine settings go in `server/scripts/run-server.env` (copy the `.sample` file). For voice features add `--features voice-text`; see the [book](https://jwkunz.github.io/LANline/api/voice-text.html). The Windows and macOS build steps are the ones in [ci.yml](.github/workflows/ci.yml).

**Android.** Needs JDK 17, the Android SDK (platform 35) and Node.

```bash
cd client/Android
./gradlew :app:assembleDebug       # builds the web client first, then the APK
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Pass `-PskipWebBuild` to reuse an existing `client/web/dist`. CI signs the release APK with the key in the repository's `RELEASE_*` secrets. A local `assembleRelease` without them produces an unsigned APK.

**Book.** Needs [mdBook](https://rust-lang.github.io/mdBook/).

```bash
mdbook serve book --open
python3 book/examples/check_examples.py    # runs the examples against a demo server
```

## Continuous integration

- **`ci.yml`** runs on pushes to `main`, tags and pull requests: checks the version files agree, builds the web bundle, builds and tests the demo and radio servers on Linux, macOS and Windows, starts each packaged server as a smoke test, builds the release APK, and runs lint and voice-feature checks.
- **On a `v*` tag** it also publishes a GitHub release with the six server archives and the APK.
- **`pages.yml`** builds the book and deploys it to GitHub Pages when `book/` changes on `main`.

CI has no radio attached, so it proves the radio builds start, not that they work with hardware.

## Versioning and releasing

```bash
node scripts/version.mjs                # print the version
node scripts/version.mjs set 2.9.0      # update VERSION, Cargo and npm files
node scripts/version.mjs check          # fail if they disagree
```

Add notes under `docs/build_notes/`, commit, then tag:

```bash
git tag v2.9.0 && git push origin v2.9.0
```

CI refuses to release if the tag doesn't match `VERSION`. The Android `versionName` and `versionCode` (`major*10000 + minor*100 + patch`) are derived from `VERSION`.

## Legal and privacy

Receiving the services LANline decodes is generally lawful in the U.S. **Transmitting is regulated and disabled by default**: amateur transmission needs a licence, and a general-purpose SDR is not certified for FRS or GMRS. The only internet traffic is the optional aircraft and ship lookup (`--flight-lookup false` turns it off). See [docs/legal.md](docs/legal.md). Not legal advice; no warranty.

## License

MIT. See [LICENSE](LICENSE). Copyright © 2026 Numerius Engineering LLC.
