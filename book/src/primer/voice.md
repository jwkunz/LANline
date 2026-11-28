# Voice signals

## NOAA Weather Radio

A U.S. government service that broadcasts weather around the clock on seven
frequencies: **162.400, 162.425, 162.450, 162.475, 162.500, 162.525 and
162.550 MHz**. It is narrowband FM, strong, and always on, which makes it the
ideal first test. In LANline this is the `nbfm` mode.

## FM broadcast

**88 to 108 MHz**, with stations 200 kHz apart in North America. Wide FM
(75 kHz deviation) carries high-quality sound, plus a quiet 19 kHz **pilot
tone** and extra signals for stereo. LANline's `wbfm` mode plays it in mono.

## AM broadcast

**530 to 1700 kHz** in North America, stations 10 kHz apart. At night these
waves bounce off the ionosphere and distant stations appear. Many SDRs are weak
this low in frequency, and a long wire antenna helps. Mode: `am`.

## FRS walkie-talkies

The **Family Radio Service** is 22 fixed channels near 462 and 467 MHz, using
narrow FM. No licence is needed to use an approved FRS radio. Several channels
are shared with **GMRS**, which needs a licence and allows more power.

| Channels | Frequencies | FRS power limit |
|---|---|---:|
| 1 – 7 | 462.5625 – 462.7125 MHz | 2 W |
| 8 – 14 | 467.5625 – 467.7125 MHz | 0.5 W |
| 15 – 22 | 462.5500 – 462.7250 MHz | 2 W |

Mode: `frs`.

## Amateur ("ham") radio

Licensed hobbyists have many bands. These are the U.S. VHF and UHF bands LANline
organizes in its `ham` mode:

| Band | Frequencies | Popular FM calling frequency |
|---|---|---:|
| 6 m | 50 – 54 MHz | 52.525 MHz |
| 2 m | 144 – 148 MHz | 146.520 MHz |
| 1.25 m | 222 – 225 MHz | 223.500 MHz |
| 70 cm | 420 – 450 MHz | 446.000 MHz |
| 33 cm | 902 – 928 MHz | 927.500 MHz |
| 23 cm | 1240 – 1300 MHz | 1294.500 MHz |

Within each band, voluntary **band plans** reserve parts for different kinds of
operation, so check before transmitting.

### Simplex and repeaters

- **Simplex**: radios talk directly, on one frequency.
- **Repeater**: a station on a high site listens on one frequency (the
  **input**) and retransmits on another (the **output**). The gap is the
  **offset**: commonly 600 kHz on 2 m and 5 MHz on 70 cm. You listen to the
  output and transmit on the input.

### Tone squelch: CTCSS and DCS

**Squelch** mutes the speaker when there is only noise. Sharing a frequency
brings a second problem: you hear everyone. Tone systems add a hidden code
below the voice range, and the receiver opens only for the right code.

- **CTCSS** ("PL tone"): a continuous low tone, one of 50 standard values from
  67.0 to 254.1 Hz. Many repeaters require it before they will relay you.
- **DCS**: a repeating digital code sent at 134.4 bits per second, written as
  three digits such as D023. It uses an error-correcting **Golay code**, so it
  survives some noise.

Neither provides privacy. Anyone can listen without the code.
