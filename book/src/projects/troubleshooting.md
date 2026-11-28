# Troubleshooting

Start by reading the messages in the server's terminal. Most problems explain
themselves there.

## Quick checks

1. Can the server computer open `http://localhost:8730/`?
2. Does `SoapySDRUtil --find` list your radio? (Radio builds only.)
3. Does **Debug Tone** play? If so, the server, network and audio are fine.

## The page will not open

| Symptom | Likely cause | Fix |
|---|---|---|
| Works on the server, not elsewhere | firewall | allow LANline on private networks ([Linux](../getting-started/install-linux.md#open-the-firewall-if-you-use-one), [Windows](../getting-started/install-windows.md)) |
| `lanline.local` fails | mDNS not supported or blocked | use the IP address |
| Nothing from a phone | guest Wi-Fi isolates devices | join the main network |
| "Connection refused" | server not running, or another port | check the printed address |
| Address starts with `https` but you typed `http` | `--tls` is on | use `https://` |
| "Address already in use" | another copy is running | stop it, or use `--c2-port` |

## No radio found

- **Demo build?** It never finds radios. Download the `-radio` build.
- Another program (GQRX, SDR#) is using the radio. Close it.
- Try another USB cable and port; avoid hubs. Some cables only carry power.
- **Linux:** are you in `plugdev`, and did you log in again?
  `SoapySDRUtil --find` working with `sudo` but not without is a permissions
  problem.
- **Windows:** redo [Zadig](../getting-started/install-windows.md#part-3-install-the-usb-driver-with-zadig),
  and confirm PothosSDR is on the PATH.

## The server will not start

| Message mentions | Fix |
|---|---|
| `libSoapySDR` not found | install SoapySDR (see the [Linux](../getting-started/install-linux.md) or [macOS](../getting-started/install-macos.md) chapter) |
| `SoapySDR.dll` not found | add PothosSDR's `bin` folder to the PATH |
| `GLIBC_...` not found | your Linux is older than supported (needs glibc 2.35) |
| `libopus.so.0` not found | keep it beside `lanline-server` |
| macOS "cannot be opened" | `xattr -dr com.apple.quarantine lanline` |

## No sound

- Press **Play**: browsers block sound until you click.
- Is the radio started? Is the squelch open? Lower `squelch_db` to test.
- Audio travels over **UDP** on a port chosen at startup; a firewall may pass the
  page but block sound. Fix the port with `--audio-out-port 8740` and allow it.
- VPNs on either device can break the connection. Try with them off.

## Poor reception

| Symptom | Try |
|---|---|
| Faint, hissy | more gain; better antenna; move it higher |
| Distorted, stations in the wrong places | **less** gain |
| Strong signal but garbled, especially on UHF | set the [frequency correction](../primer/sdr.md#quirks-you-will-meet) |
| Choppy | check overruns; lower the sample rate; close other programs |
| Buzzing everywhere | turn off nearby electronics one at a time |
| Weak AM on a HackRF | expected below 30 MHz; use a long wire |

## No aircraft, ships or packets

- Check the frequency (`adsb` needs 1090000000; the web page sets it for you).
- Use an antenna suited to the band.
- Ships require a location near water. APRS may be quiet for minutes.
- A reference position far from you hides everything beyond the range limit.

## Microphone, camera or location do not work

The page must be **secure**: start with `--tls`, or use `localhost`.

## API errors

See [How the API works](../api/basics.md#errors). `401` after a while usually
means your script stopped sending heartbeats.

## Reporting a problem

Open an [issue](https://github.com/jwkunz/LANline/issues) with:

- your operating system, the download name and version;
- your radio;
- the server's messages;
- what you did, what you expected, and what happened.

Remove any personal details, such as your location, first.
