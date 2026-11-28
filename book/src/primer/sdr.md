# Software-defined radio

A traditional radio is built for one job: its circuits tune and demodulate one
kind of signal. A **software-defined radio (SDR)** does only the essential
hardware work, capturing a slice of spectrum as numbers, and lets software do
the rest. One device can become a weather radio, an aircraft tracker or a
picture receiver by changing programs.

![Antenna to SDR to LANline server to your devices](../images/system.svg)

## What the hardware does

1. **Amplify** the signal from the antenna.
2. **Mix** it down: shift the slice you asked for to near zero frequency. The
   frequency you tune to is set by the **local oscillator (LO)**.
3. **Filter** away everything outside the slice.
4. **Sample**: measure the signal millions of times per second and send the
   numbers to the computer over USB.

## IQ samples

Each measurement is a **pair** of numbers called **I** (in-phase) and **Q**
(quadrature). Think of an arrow on a dial:

![An IQ sample drawn as an arrow with I and Q parts](../images/iq.svg)

With only one number per instant you could not tell a signal slightly *above*
the tuned frequency from one slightly *below* it. With two, the arrow's
direction of spin answers that. Everything the demodulator needs is here:

- AM: watch the arrow's **length**.
- FM: watch how fast its **angle** changes.

## Sample rate

The **sample rate** is the number of IQ pairs per second. It equals the width of
spectrum you can see at once. At 2,000,000 samples per second (written
2 Msps), you see 2 MHz: enough for about ten FM broadcast stations.

Higher rates show more but make more work for the computer and the USB port.

(Engineers will recognize the **Nyquist** rule: you must sample at least twice
as fast as the fastest change you want to capture. With IQ pairs, the usable
span equals the sample rate.)

## From millions of samples to sound

LANline's server processes the stream in stages:

1. **Shift** the wanted channel to the exact centre.
2. **Filter** out the neighbours.
3. **Decimate**: throw away surplus samples, safely, now that the signal is
   narrow. 2,000,000 per second might become 50,000.
4. **Demodulate** (FM, AM, ...).
5. **Resample** to 48,000 audio samples per second.
6. **Compress** with the Opus codec and send it to your browser.

## The waterfall

A mathematical tool called the **Fast Fourier Transform (FFT)** splits a batch
of samples into the strengths of many frequencies. Plot that and you get a
**spectrum**: frequency across, strength up. Stack the plots over time, using
colour for strength, and you get a **waterfall**. Signals appear as stripes. It
is the quickest way to find out what is on the air. LANline's *Analysis* mode
draws one.

## Quirks you will meet

**The centre spike.** Many SDRs show a false signal exactly where they are
tuned. The cure is **offset tuning**: tune a little to one side and shift back
in software. LANline does this with `lo_offset_hz`.

**Frequency error.** The crystal that sets the SDR's timing is never perfect.
The error is measured in **parts per million (ppm)**. 10 ppm at 462 MHz is
4.6 kHz, enough to garble a narrow channel. The setting `freq_correction_ppm`
fixes it.

**Overload and images.** Too much gain makes strong stations appear where they
are not. Turn the gain down.

**Overruns.** If the computer cannot keep up, samples are lost and audio stutters.

## Common devices

| Device | Tunes | Transmits | Notes |
|---|---|:---:|---|
| RTL-SDR | about 24 MHz – 1.7 GHz | no | inexpensive, good first radio |
| HackRF One | 1 MHz – 6 GHz | yes | wide range, one direction at a time |
| ADALM-Pluto | 70 MHz – 6 GHz (as LANline reports it) | yes | cannot reach AM or HF unmodified |

A radio that can only do one direction at a time is **half-duplex**. When
LANline transmits with a HackRF, reception pauses.

## SoapySDR

Every SDR brand speaks its own language. **SoapySDR** is a translator: LANline
asks SoapySDR, and a small plugin for your device does the rest. That is why
the installation chapters have you install SoapySDR and a plugin.
