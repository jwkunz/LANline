# Antennas and range

The antenna is the most important part of a receiving station. A better antenna
improves reception more than any software setting.

## Size matches wavelength

An antenna works best when its size suits the wavelength. Two simple designs
cover most needs:

**Half-wave dipole**: two wires or rods in a line, fed in the middle.

> total length in metres ≈ 143 ÷ frequency in MHz

**Quarter-wave whip**: one rod standing on a metal surface (the *ground
plane*), such as a car roof or a few horizontal wires.

> length in metres ≈ 71.5 ÷ frequency in MHz

| What you want to hear | Frequency | Quarter-wave whip |
|---|---:|---:|
| FM broadcast | 98 MHz | 73 cm |
| Weather radio and ships | 162 MHz | 44 cm |
| 2 m amateur | 146 MHz | 49 cm |
| FRS | 462 MHz | 15.5 cm |
| ADS-B aircraft | 1090 MHz | 6.6 cm |

The small whip that came with your SDR is usually cut for one band and weak on
the others. A telescopic antenna you can adjust to these lengths is a cheap,
big improvement.

AM broadcast waves are hundreds of metres long, so no practical antenna is a
quarter wave there. A long wire, strung as far as you can, helps a great deal.

## Polarization

Waves have an orientation. A vertical antenna sends vertically polarized waves
and receives them best. Voice radios, ships, aircraft and APRS use **vertical**
antennas, so stand yours upright. A mismatch can cost 20 dB or more.

## Height beats power

VHF and UHF travel in nearly straight lines, so the curve of the Earth limits
range. The distance to the radio horizon is roughly:

> kilometres ≈ 4.1 × (√transmitter height + √receiver height), heights in metres

| Receiver antenna | Hearing | Rough maximum range |
|---|---|---:|
| 2 m up (desk by a window) | a ship's antenna 10 m up | 19 km |
| 10 m up (roof) | a ship's antenna 10 m up | 26 km |
| 2 m up | an airliner at 10,000 m | 420 km |

This is why a modest receiver can hear aircraft hundreds of kilometres away but
only nearby ships. Hills and buildings shorten these distances. Moving an
antenna from a basement to an upstairs window often turns silence into signals.

HF behaves differently: it can bounce off the **ionosphere**, an electrically
charged layer high in the atmosphere, and cross oceans. How well that works
changes with time of day, season and the Sun's activity.

## Cables lose signal

Coaxial cable weakens signals, more at higher frequencies. Ten metres of thin
cable can lose half the power or more at 1090 MHz. Keep cables short, use
thicker low-loss cable for long runs, or put the SDR and a small computer near
the antenna. Because LANline works over your network, you can do exactly that:
run the server in the attic and listen from the sofa.

## Gain controls

An SDR has adjustable **gain** (amplification).

- **Too little**: weak signals sink into the receiver's own noise.
- **Too much**: strong signals overload it, creating phantom signals and
  distortion everywhere.

Raise the gain until the background noise just begins to rise, then stop. If
you see the same station appearing in several places, turn it down.

## Safety

- Never mount antennas where they could touch power lines. This kills people.
- Outdoor antennas need lightning protection, or should be disconnected during
  storms.
- Never transmit into a missing or badly matched antenna: the reflected power
  can damage the radio.
