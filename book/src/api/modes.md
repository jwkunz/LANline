# Modes and their settings

A **mode** decides how the radio signal is interpreted. Choose it with the `mode`
field of the radio configuration; adjust it with `mode_params`.

```sh
curl "$URL/api/v1/modes"                     # the full catalogue, as JSON
```

```python
radio.patch("/radio", {"mode": "ham", "frequency_hz": 146_520_000,
                       "mode_params": {"ctcss_hz": 100.0}})
```

## Rules to remember

- **Changing `mode` resets `mode_params`** to that mode's defaults, plus any you
  send in the same request.
- **Changing `mode` does not change the frequency** or sample rate. Send
  `frequency_hz` too.
- **Settings are checked.** A name the mode does not have, a value that is not a
  number, or one outside the ranges below is refused with `422`, and nothing
  changes. A DCS code must be written with the digits 0 to 7.

## Which frequency to send

| Mode | `frequency_hz` |
|---|---|
| `nbfm`, `wbfm`, `am`, `frs`, `ham`, `sstv`, `apt` | the station you want |
| `adsb` | `1090000000` |
| `aprs` | `144390000` in North America |
| `ais` | not used: both AIS channels are received |
| `analysis` | the centre of the slice to look at |
| `debug_tone` | not used |

## Two text settings for SSTV

`sstv` also reads two settings that are words, so they are not in the catalogue:

| Setting | Values | Meaning |
|---|---|---|
| `demod` | `usb` (default), `lsb`, `fm` | how to receive: FM for VHF and the Space Station, USB/LSB for HF |
| `mode` | `auto` (default), `robot36`, `scottie1`, `scottie2`, `scottiedx`, `martin1`, `martin2`, `pd120`, `pd180` | the picture format |

<!-- GENERATED: start -->

## `nbfm`: Narrowband FM

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `deviation_hz` | 5000 | 1000 to 15000 | Hz | how far the FM signal swings |
| `channel_bw_hz` | 16000 | 8000 to 25000 | Hz | width of the channel filter |
| `deemphasis_us` | 75 | 0, 50, 75 | us | treble correction (75 in North America, 50 in much of the world, 0 off) |
| `audio_lpf_hz` | 3400 | 1000 to 8000 | Hz | highest audio frequency kept |
| `squelch_db` | -80 | -120 to 0 | dBFS | mute below this signal level |
| `noise_squelch` | 0.18 | 0.02 to 2 | ratio | mute when the audio is mostly hiss; smaller is stricter |

## `wbfm`: Wideband FM (broadcast)

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `deviation_hz` | 75000 | 50000 to 100000 | Hz | how far the FM signal swings |
| `channel_bw_hz` | 200000 | 120000 to 256000 | Hz | width of the channel filter |
| `deemphasis_us` | 75 | 0, 50, 75 | us | treble correction (75 in North America, 50 in much of the world, 0 off) |
| `audio_lpf_hz` | 15000 | 5000 to 17000 | Hz | highest audio frequency kept |
| `squelch_db` | -120 | -120 to 0 | dBFS | mute below this signal level |
| `noise_squelch` | 2 | 0.02 to 2 | ratio | mute when the audio is mostly hiss; smaller is stricter |

## `am`: AM (mediumwave / shortwave)

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `channel_bw_hz` | 10000 | 6000 to 16000 | Hz | width of the channel filter |
| `audio_lpf_hz` | 5000 | 2000 to 8000 | Hz | highest audio frequency kept |
| `squelch_db` | -80 | -120 to 0 | dBFS | mute below this signal level |
| `noise_squelch` | 0.5 | 0.02 to 2 | ratio | mute when the audio is mostly hiss; smaller is stricter |

## `frs`: FRS (Family Radio Service, 462/467 MHz)

Can transmit.

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `deviation_hz` | 4000 | 1000 to 5000 | Hz | how far the FM signal swings |
| `channel_bw_hz` | 14000 | 8000 to 16000 | Hz | width of the channel filter |
| `deemphasis_us` | 0 | 0, 50, 75 | us | treble correction (75 in North America, 50 in much of the world, 0 off) |
| `audio_lpf_hz` | 3000 | 1000 to 4000 | Hz | highest audio frequency kept |
| `squelch_db` | -80 | -120 to 0 | dBFS | mute below this signal level |
| `noise_squelch` | 0.3 | 0.02 to 2 | ratio | mute when the audio is mostly hiss; smaller is stricter |
| `tx_mic_gain` | 2.5 | 1 to 32 | x | transmit: microphone boost |

## `ham`: Amateur NBFM (VHF/UHF FM simplex & repeaters)

Can transmit.

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `deviation_hz` | 5000 | 1000 to 8000 | Hz | how far the FM signal swings |
| `channel_bw_hz` | 16000 | 8000 to 25000 | Hz | width of the channel filter |
| `deemphasis_us` | 0 | 0, 50, 75 | us | treble correction (75 in North America, 50 in much of the world, 0 off) |
| `audio_lpf_hz` | 3400 | 1000 to 8000 | Hz | highest audio frequency kept |
| `squelch_db` | -80 | -120 to 0 | dBFS | mute below this signal level |
| `noise_squelch` | 0.35 | 0.02 to 2 | ratio | mute when the audio is mostly hiss; smaller is stricter |
| `tx_mic_gain` | 2.5 | 1 to 32 | x | transmit: microphone boost |
| `ctcss_hz` | 0 | 0 to 260 | Hz | CTCSS tone required (0 = off) |
| `ctcss_squelch` | 1 | 0, 1 | bool | 1 = mute without the tone, 0 = only report it |
| `dcs_code` | 0 | 0 to 777 | octal | DCS code, e.g. 23 for D023 (0 = off; ignored if a CTCSS tone is set) |
| `dcs_invert` | 0 | 0, 1 | bool | 1 = inverted DCS code |
| `dcs_squelch` | 1 | 0, 1 | bool | 1 = mute without the code, 0 = only report it |

## `apt`: NOAA APT (137 MHz weather satellite)

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `deviation_hz` | 17000 | 10000 to 25000 | Hz | how far the FM signal swings |
| `channel_bw_hz` | 40000 | 20000 to 60000 | Hz | width of the channel filter |
| `max_lines` | 1200 | 100 to 4000 | lines | scan lines of picture to keep |

## `sstv`: SSTV (slow-scan TV — HF SSB / 2 m FM / ISS 145.800)

Can transmit.

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `deviation_hz` | 5000 | 2000 to 15000 | Hz | how far the FM signal swings |
| `channel_bw_hz` | 16000 | 6000 to 40000 | Hz | width of the channel filter |
| `bfo_offset_hz` | 0 | -3000 to 3000 | Hz | SSB fine tuning |
| `slant_ppm` | 0 | -2000 to 2000 | ppm | straightens a tilted picture |
| `tx_gain_db` | 30 | 0 to 89 | dB | transmit: radio gain |
| `tx_deviation_hz` | 5000 | 1000 to 8000 | Hz | transmit: FM deviation |

## `aprs`: APRS (144.390 MHz packet — position/status/message)

Can transmit.

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `tx_gain_db` | 30 | 0 to 89 | dB | transmit: radio gain |
| `tx_deviation_hz` | 3000 | 1000 to 5000 | Hz | transmit: FM deviation |
| `reference_lat` | 0 | -90 to 90 | deg | your latitude (0 and 0 = not set) |
| `reference_lon` | 0 | -180 to 180 | deg | your longitude |
| `max_range_km` | 300 | 10 to 2000 | km | ignore positions farther than this |
| `trail_seconds` | 1800 | 60 to 21600 | s | how much track history to keep |
| `forget_seconds` | 3600 | 300 to 86400 | s | drop a contact after this much silence |

## `ais`: AIS (161.975 / 162.025 MHz vessels)

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `reference_lat` | 0 | -90 to 90 | deg | your latitude (0 and 0 = not set) |
| `reference_lon` | 0 | -180 to 180 | deg | your longitude |
| `max_range_nm` | 60 | 5 to 200 | NM | ignore positions farther than this (nautical miles) |
| `trail_seconds` | 600 | 30 to 3600 | s | how much track history to keep |
| `forget_seconds` | 900 | 60 to 3600 | s | drop a contact after this much silence |

## `adsb`: ADS-B (1090 MHz aircraft)

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `reference_lat` | 0 | -90 to 90 | deg | your latitude (0 and 0 = not set) |
| `reference_lon` | 0 | -180 to 180 | deg | your longitude |
| `max_range_nm` | 250 | 10 to 500 | NM | ignore positions farther than this (nautical miles) |
| `trail_seconds` | 120 | 10 to 600 | s | how much track history to keep |
| `forget_seconds` | 60 | 10 to 600 | s | drop a contact after this much silence |
| `fix_errors` | 1 | 0, 1 | bool | 1 = repair single-bit errors |

## `analysis`: Receiver Analysis (FFT panadapter + waterfall)

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `fft_size` | 4096 | 1024, 2048, 4096, 8192, 16384 | bins | number of frequency bins |
| `window` | 0 | 0, 1, 2, 3 | code | 0 Hann, 1 Blackman, 2 Blackman-Harris, 3 rectangular |
| `frame_rate_hz` | 20 | 1 to 60 | fps | waterfall rows per second |
| `averaging` | 0.5 | 0 to 0.98 | ratio | smoothing of the spectrum line |

## `debug_tone`: Debug Tone (A4 440 Hz)

| Setting | Default | Allowed | Unit | Meaning |
|---|---:|---|---|---|
| `tone_hz` | 440 | 20 to 20000 | Hz | test tone pitch |
| `level_dbfs` | -12 | -60 to -1 | dBFS | test tone loudness |

<!-- GENERATED: end -->
