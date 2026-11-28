# Putting information on a wave

A plain wave, steady in strength and frequency, carries no information. It is
called a **carrier**. **Modulation** means changing the carrier in step with the
message. **Demodulation** is the receiver undoing it.

![A message wave, then the same message sent as AM and as FM](../images/am-fm.svg)

## AM: amplitude modulation

The carrier's **strength** rises and falls with the audio. It is simple to
receive, but noise (lightning, motors) also changes strength, so AM crackles.
AM broadcast and aircraft voice radios use it.

## FM: frequency modulation

The carrier's **frequency** moves up and down with the audio. The receiver only
cares about frequency, so strength changes are largely ignored and the sound is
clean.

The furthest the frequency moves from centre is the **deviation**. More
deviation means louder recovered audio and a wider signal. A useful estimate of
FM bandwidth is **Carson's rule**:

> bandwidth ≈ 2 × (deviation + highest audio frequency)

| Use | Deviation | Audio up to | Bandwidth |
|---|---:|---:|---:|
| FRS (legal limit) | 2.5 kHz | 3 kHz | about 11 kHz |
| Amateur / weather radio | 5 kHz | 3 kHz | about 16 kHz |
| FM broadcast, mono | 75 kHz | 15 kHz | about 180 kHz |

FM also has a **capture effect**: when two signals share a frequency, the
stronger one usually takes over completely.

**Pre-emphasis and de-emphasis.** Transmitters boost the treble before sending
and receivers cut it again, which also cuts hiss. The amount is a time constant
in microseconds: 75 µs in North America, 50 µs in much of the world. That is
LANline's `deemphasis_us` setting.

## SSB: single sideband

An AM signal contains two mirror-image copies of the audio (the **sidebands**)
plus the carrier. SSB sends just one sideband and no carrier, using less than
half the bandwidth and putting all the power into the message. **USB** is the
upper sideband and **LSB** the lower. Tune slightly wrong and voices sound like
cartoon ducks. Long-distance amateur radio relies on SSB; LANline uses it to
receive HF slow-scan television.

## Sending digital data

Data is a stream of ones and zeros. The same ideas apply, but the carrier jumps
between a few fixed states, called **symbols**.

| Method | How a bit is shown | Used by |
|---|---|---|
| **PPM** (pulse position) | *when* a short pulse occurs | ADS-B |
| **FSK** (frequency shift keying) | *which* of two frequencies | many data links |
| **GMSK** | FSK with the jumps smoothed to save bandwidth | AIS |
| **AFSK** (audio FSK) | which of two **audio tones**, sent over ordinary FM | APRS |

The number of symbols per second is the **baud rate**.

Data receivers add safeguards:

- A **preamble**: a known pattern that announces "a message starts here" and
  lets the receiver lock its timing.
- A **checksum** or **CRC**: a number calculated from the message. The receiver
  calculates it again; if the two differ, the message was damaged and is thrown
  away. This is why decoded data is either right or absent, while a weak voice
  signal just gets noisy.

## Subcarriers

Sometimes a message is first turned into audio tones, and those tones then
modulate the carrier. The inner tone is a **subcarrier**. APRS, SSTV and
satellite APT all work this way: layers of modulation, peeled off one at a time.
