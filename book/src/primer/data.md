# Data signals: ADS-B, AIS, APRS

These three are public position reports. Aircraft, ships and radio amateurs
announce where they are so that others can see them.

## ADS-B: aircraft

**Automatic Dependent Surveillance – Broadcast**, on **1090 MHz**.

An aircraft determines its position from satellite navigation and broadcasts it,
unasked, about twice a second, along with its identity, altitude and speed.

How a message is built:

- Bits are sent at **1 million per second** using **pulse position
  modulation**: each microsecond is split in half, and a pulse in the first half
  means 1, in the second half means 0.
- A fixed 8 µs **preamble** marks the start.
- A long message is 112 bits, including a 24-bit **CRC** check.
- Each aircraft has a 24-bit **ICAO address**, written as six hexadecimal
  digits such as `a1b2c3`. It identifies the airframe.

**Compact Position Reporting.** To save bits, positions are sent in two
alternating formats, "even" and "odd". A receiver combines one of each to work
out an unambiguous location. That is why an aircraft may appear in your list a
moment before it appears on the map.

Range depends on line of sight: often 200 km or more with an antenna by a
window, since aircraft are so high.

## AIS: ships

**Automatic Identification System**, on **161.975 MHz** and **162.025 MHz**.

Ships and shore stations broadcast position, course and speed, and less often
their name, size and destination.

- **GMSK** at **9,600 bits per second**.
- Each ship has a nine-digit **MMSI** number.
- Ships share the two channels by **time slots**: each minute is divided into
  2,250 slots per channel, and each transmitter reserves its own, so they rarely
  collide.
- Two classes: **Class A** for large commercial ships, **Class B** for smaller
  craft, which report less often at lower power.

You need to be near water, ideally with a high antenna.

## APRS: radio amateurs

The **Automatic Packet Reporting System**, created by Bob Bruninga, WB4APR. In
North America it uses **144.390 MHz** (Europe uses 144.800 MHz).

Hams send positions, weather readings, status notes and short text messages.

- **AFSK**: two audio tones, 1200 Hz and 2200 Hz, at **1,200 bits per second**,
  carried on narrowband FM. This is the old Bell 202 telephone modem standard.
- Messages are packaged as **AX.25** frames, with sender and destination
  callsigns and a checksum.
- **Digipeaters** repeat packets to extend range. A **path** such as
  `WIDE1-1,WIDE2-1` says how many times a packet may be repeated.
- **IGates** pass packets to the internet.

An APRS packet written as text (the **TNC2** format LANline shows):

```
N0CALL-9>APRS,WIDE1-1,WIDE2-1:!4903.50N/07201.75W>On my way
```

`N0CALL-9` is the sender (the `-9` suffix often means a car), `APRS` the
destination, then the path, and after the colon the content: a position, a symbol
and a comment.

## Sharing what you decode

LANline can forward each of these feeds to other popular programs over TCP.
See [Aircraft, ships and APRS](../api/trackers.md).
