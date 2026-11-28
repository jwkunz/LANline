# Picture signals: SSTV and APT

## SSTV: slow-scan television

Amateurs send still pictures over ordinary voice radios by turning each pixel
into an audio tone. It sounds like warbling chirps.

| Tone | Meaning |
|---:|---|
| 1200 Hz | sync: "new line starts here" |
| 1500 Hz | black |
| 2300 Hz | white |
| in between | shades |

A picture begins with a **VIS header**, a short code naming the format, so the
receiver knows how to read it. The picture then arrives line by line.

| Format | Size | Approximate time |
|---|---|---:|
| Robot 36 | 320 × 240 | 36 s |
| Scottie 2 | 320 × 256 | 71 s |
| Martin 2 | 320 × 256 | 58 s |
| Scottie 1 | 320 × 256 | 110 s |
| Martin 1 | 320 × 256 | 114 s |
| PD 120 | 640 × 496 | 126 s |
| PD 180 | 640 × 496 | 187 s |
| Scottie DX | 320 × 256 | 269 s |

Slower formats give cleaner pictures. If the sender's clock and yours differ
slightly, the image **slants**; a small correction straightens it.

Where to listen:

- **145.800 MHz FM**: the International Space Station, during announced events.
- **14.230 MHz USB**: the busiest HF frequency (needs an SDR that works on HF
  and a suitable antenna).
- **144.500 MHz FM**: local VHF activity.

## APT: weather-satellite pictures

**Automatic Picture Transmission** was an analog format that U.S. polar-orbiting
weather satellites used on **137 MHz**.

> **There are no APT satellites to receive today.** NOAA retired the last three:
> NOAA-18 in June 2025, then NOAA-19 and NOAA-15 in August 2025. LANline's `apt`
> mode remains useful for studying the format and for processing replayed
> recordings, but you will not receive a new picture from orbit with it. The
> satellite pass predictions in the web client are for satellites that no longer
> transmit.

It is still a lovely example of layered modulation:

1. The satellite scanned the Earth one line at a time, two lines per second.
2. Pixel brightness set the **strength** (AM) of a **2400 Hz tone**.
3. That tone **frequency modulated** the 137 MHz carrier.

Each line held two images side by side, taken in different kinds of light, with
**sync pulses** to mark the edges. A pass lasted ten to fifteen minutes as the
satellite crossed the sky.

Newer satellites, such as the Russian Meteor-M series, send pictures digitally
in a format called **LRPT**. LANline does not decode it.
