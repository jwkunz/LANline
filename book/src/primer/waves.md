# Waves and frequencies

Radio is light you cannot see. A transmitter pushes electric charge back and
forth in an antenna, and that motion sends out an **electromagnetic wave** that
travels at the speed of light, about **300,000 kilometres per second**. When
the wave passes another antenna, it pushes the charge there back and forth too,
very faintly. A receiver's job is to find that faint wiggle and turn it back
into something useful.

![A wave, with one wavelength and the amplitude marked](../images/wavelength.svg)

## Four words to know

| Word | Meaning | Unit |
|---|---|---|
| **Frequency** | how many complete wiggles happen each second | hertz (Hz) |
| **Wavelength** | how far the wave travels during one wiggle | metres (m) |
| **Amplitude** | how big the wiggle is: the signal's strength | volts, or dB |
| **Phase** | where in its cycle the wave is at a given instant | degrees |

Frequencies in radio are large, so we use prefixes:

- 1 kHz (kilohertz) = 1,000 Hz
- 1 MHz (megahertz) = 1,000,000 Hz
- 1 GHz (gigahertz) = 1,000,000,000 Hz

LANline's API always uses plain hertz. NOAA Weather Radio on 162.550 MHz is
written `162550000`.

## Frequency and wavelength are two views of one thing

Because every radio wave travels at the same speed, knowing the frequency tells
you the wavelength:

> **wavelength = speed of light ÷ frequency**

The handy version, good enough for building antennas:

> **wavelength in metres = 300 ÷ frequency in MHz**

| Signal | Frequency | Wavelength |
|---|---:|---:|
| AM broadcast | 1 MHz | 300 m |
| FM broadcast | 100 MHz | 3 m |
| 2 m amateur band | 146 MHz | about 2 m (hence the name) |
| FRS walkie-talkies | 462 MHz | 65 cm |
| Aircraft ADS-B | 1090 MHz | 28 cm |

Hams often name a band by its wavelength: "2 metres" or "70 centimetres".

## The spectrum

The **spectrum** is the whole range of frequencies. Governments divide it into
slices and decide who may use each one, which is why aircraft, ships, police
and broadcasters do not talk over each other.

| Range name | Frequencies | Things you will find there |
|---|---|---|
| MF (medium frequency) | 0.3 – 3 MHz | AM broadcast |
| HF (high frequency) | 3 – 30 MHz | shortwave, long-distance amateur radio |
| VHF (very high frequency) | 30 – 300 MHz | FM broadcast, aircraft voice, ships, weather radio, 2 m amateur |
| UHF (ultra high frequency) | 300 MHz – 3 GHz | walkie-talkies, 70 cm amateur, ADS-B, GPS, phones, Wi-Fi |

A signal does not occupy a single exact frequency. It takes up a small span
around it, called its **bandwidth**. A voice channel is about 10–16 kHz wide.
An FM broadcast station is about 200 kHz wide, which is why stations are spaced
that far apart on the dial.

## Decibels, without fear

Radio signal strengths vary enormously. A strong local station can deliver a
trillion times more power than a weak distant one. Decibels (**dB**) squeeze
that range into small numbers by counting *multiplications* as *additions*:

| Change | Power is multiplied by |
|---:|---:|
| +3 dB | about 2 |
| +10 dB | 10 |
| +20 dB | 100 |
| +30 dB | 1,000 |
| −10 dB | 1/10 |

So +13 dB is "ten times, then double", or 20 times the power.

A plain dB value compares two things. A suffix says what it is compared to:

- **dBm**: compared to one milliwatt. Used for transmitter power.
- **dBFS**: decibels relative to **full scale**, the largest value a digital
  receiver can represent. LANline reports signal strength this way. **0 dBFS is
  the maximum, and everything else is negative.** −20 dBFS is strong, −70 dBFS
  is weak. These numbers are not calibrated: they change when you change the
  receiver's gain.

**Signal-to-noise ratio (SNR)** is how far a signal stands above the background
hiss, in dB. It matters more than raw strength. A modest signal in a quiet spot
can be easier to copy than a strong one in a noisy room.

## Noise

Every receiver hears noise: random energy from the sky, from its own
electronics, and from nearby gadgets. Cheap power supplies, LED lamps,
computers and USB cables are common culprits. If a signal disappears when you
plug something in, you have found a noise source.

Next: [Antennas and range](antennas.md).
