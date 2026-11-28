# Using each mode

Pick a mode in the **Mode** strip at the top of the page. A mode greys out if your
radio cannot tune that low or high.

| Mode on screen | API name | What you get |
|---|---|---|
| NOAA Weather | `nbfm` | weather broadcasts |
| FM Broadcast | `wbfm` | music and talk, in mono |
| AM Radio | `am` | mediumwave and shortwave |
| FRS | `frs` | walkie-talkie channels |
| Amateur FM | `ham` | ham simplex and repeaters |
| ADS-B | `adsb` | aircraft on a radar display |
| AIS | `ais` | ships |
| APRS | `aprs` | amateur position reports and messages |
| SSTV | `sstv` | pictures sent over radio |
| NOAA APT | `apt` | weather-satellite pictures (satellites retired) |
| Analysis | `analysis` | spectrum and waterfall |
| Debug Tone | `debug_tone` | 440 Hz test tone, no radio |

## NOAA Weather

Choose a transmitter from the list. If the server was built with speech
recognition, a **Weather text** panel writes out the broadcast as it plays; see
[Speech and text](../api/voice-text.md).

## FM Broadcast and AM Radio

Choose a nearby station from the list, taken from the FCC's database, or use the
manual dial and **Seek**.

On a HackRF, AM reception is weak because the radio has no filtering below about
30 MHz. Strong local stations work; use maximum gain and a long wire.

## FRS

All 22 channels, each labelled with its power limit. **Seek** steps through them.
**Scan** has the server sweep them and stop on activity.

If audio is distorted or silent while the signal is strong, your radio's
frequency is probably slightly off. Set the PPM correction in **Radio options**.

## Amateur FM

Choose a band, then a calling frequency or the manual dial. The panel shows the
voluntary band plan and warns when you are in a segment where FM is not used.

- **Sub-audible squelch**: pick the CTCSS tone or DCS code to listen only to
  matching transmissions. "Monitor" shows the tone without muting.
- The panel reports the **tone currently on the air**; **use it** copies it.
- **Repeaters** lists nearby U.S. repeaters. Tapping one tunes its output and
  remembers its offset and tone for transmitting.
- **+ Add repeater** saves your own, and accepts shorthand such as
  `146.94 - 100.0` or `442.100 +5 PL 131.8 W4ABC`.

## ADS-B, AIS and APRS

Set your location, then start the receiver. Contacts appear on the radar display
and in the list; click one for details.

Tapping an aircraft or ship looks it up on adsbdb.com or vesselfinder.com. That
sends its identifier over the internet. To keep LANline offline, start the server
with `--flight-lookup false`.

Expect aircraft within minutes with a 1090 MHz antenna by a window. Ships need a
location near water. APRS is quieter: allow several minutes.

## SSTV

> **Known problems in this version.** LANline's picture header does not match the
> standard, so **Auto** does not decode other people's transmissions
> ([#12](https://github.com/jwkunz/LANline/issues/12)). Choose the format by hand and start receiving after the header
> has passed. Other receivers may reject LANline's header, and may show its
> Scottie pictures slanted ([#13](https://github.com/jwkunz/LANline/issues/13)). Received pictures can have ragged
> edges ([#14](https://github.com/jwkunz/LANline/issues/14)).

Choose the demodulator (**FM** for 144.500 and the Space Station, **USB** or
**LSB** for HF), or press a quick-tune button, then start the receiver. The
picture paints line by line.

- **Mode: Auto** reads the picture's header. For weak signals choose the format
  yourself.
- A **slanted** picture is corrected with the **Slant** field.
- **Save PNG** keeps it.

## NOAA APT

The three satellites this mode was made for, NOAA-15, 18 and 19, **were retired
in 2025**, so there is no live signal to receive. See
[Picture signals](../primer/pictures.md#apt-weather-satellite-pictures).

## Analysis

A live spectrum and waterfall. Scroll to zoom, drag to pan, click to retune.
**Record IQ** saves raw radio samples that programs such as GQRX can replay. The
files are large: about 8 MB per second at 2 Msps.
