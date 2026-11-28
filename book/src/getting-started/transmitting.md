# Transmitting legally

**Transmitting is off by default.** Nothing in LANline keys a radio unless you
start the server with `--enable-tx` and select a radio that can transmit.

> This is a plain-language summary for the United States, not legal advice. You
> are responsible for what your radio does. Other countries have different rules,
> and some forbid transmitting with an SDR entirely.

## Amateur radio: allowed, with a licence

FCC **Part 97** lets licensed amateurs use home-built and uncertified equipment.
To transmit with LANline on amateur frequencies you need an amateur licence (the
entry-level **Technician** class covers these VHF and UHF bands), and you must:

- stay inside the band, and in a segment suited to your mode;
- **identify** with your callsign at least every ten minutes and at the end of a
  contact (LANline does not do this for you);
- use no more power than needed;
- keep unwanted emissions within limits. An SDR produces harmonics, so put a
  **filter** between it and the antenna;
- never encode messages to hide their meaning;
- stop if you cause interference.

For SSTV, use a frequency such as **144.500 MHz**. **Never transmit on
145.800 MHz**, the Space Station's downlink. Remember that a camera picture is
visible to anyone listening.

## FRS and GMRS: not with an SDR

These services require radios certified for them. **An SDR is not certified**,
at any power. LANline's FRS transmit exists for the author's own experiments and
is not presented as legal. If you want to talk on FRS, use an FRS walkie-talkie
and let LANline listen.

## Turning it on

```sh
lanline-server --tls --enable-tx
```

`--tls` is needed so the browser will allow microphone use from another device.

A **hold-to-talk** button appears in FRS and Amateur FM modes (the space bar
works too). Release to stop. The server **ends any voice transmission after 10
seconds** even if your device disconnects.

Every transmission is listed in a **transmit log**, which is kept only until the
server restarts.

**Anyone who can reach your server can transmit** while `--enable-tx` is on.
There is no password. Enable it only on a network you trust, and turn it off when
you are done.

## Radio hygiene

- Connect an antenna or dummy load before transmitting.
- Test with a second receiver nearby at low power.
- Keep transmit gain as low as will do the job.
