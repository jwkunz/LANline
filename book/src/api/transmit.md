# Transmitting from code

> **These requests put signals on the air.** Read
> [Transmitting legally](../getting-started/transmitting.md) first. A licence is
> normally required.

All need a token, a server started with `--enable-tx`, and a radio that can
transmit. Without `--enable-tx` every transmit request returns `403`.

Test for permission with the `ptt` [capability](server-devices.md#get-server).

## Push to talk: voice

Works in `frs` and `ham`, with the radio running.

| Request | Does |
|---|---|
| `POST /radio/tx/key` | start transmitting |
| `POST /radio/tx/unkey` | stop (safe to call at any time) |
| `GET /radio/tx/log` | what has been transmitted |

The **audio comes from your session's [WebRTC connection](audio.md)** as a
microphone track. A script that sends no audio transmits an unmodulated carrier
(silence).

The key request body is optional:

| Field | Default | Meaning |
|---|---:|---|
| `gain_db` | 0 | transmit gain, 0 – 61 |
| `offset_hz` | 0 | `ham` only: transmit this far from the receive frequency (repeater input) |
| `tone_hz` | 0 | `ham` only: CTCSS tone to send, 60 – 260 |
| `dcs_code`, `dcs_invert` | 0, false | `ham` only: DCS code instead of a tone |

```python
radio.post("/radio/tx/key", {"gain_db": 10, "offset_hz": -600_000, "tone_hz": 100.0})
try:
    time.sleep(3)
finally:
    radio.post("/radio/tx/unkey")
```

```json
{"keyed": true, "gain_db": 10.0, "mic_gain": 2.5, "offset_hz": -600000.0,
 "tone_hz": 100.0, "dcs_code": 0, "dcs_invert": false}
```

**The server stops every voice transmission after 10 seconds**, even if
`unkey` never arrives. Loudness and deviation come from the `tx_mic_gain` and
`deviation_hz` [mode settings](modes.md).

## Send an APRS packet

`POST /aprs/tx`, in `aprs` mode with the radio running.

| Field | Meaning |
|---|---|
| `source` | your callsign (required) |
| `dest` | destination, default `APZLNL` |
| `path` | list of digipeater names, default none |
| `gain_db`, `deviation_hz` | override the mode settings |

Plus **one** of:

| Kind | Fields |
|---|---|
| message | `message_to`, `message_text` |
| position | `lat`, `lon`, and optionally `symbol`, `comment` |
| raw | `info`: the packet's content, exactly |

```json
{"transmitted": true,
 "tnc2": "N0CALL-1>APZLNL,WIDE1-1::N0CALL-2 :Hello",
 "bytes": 36}
```

Your own packet also appears in your packet list and TNC2 feed.

```python
{{#include ../../examples/send_aprs.py}}
```

## Send an SSTV picture

> Other receivers may reject LANline's picture header in some formats, and may
> show its Scottie pictures slanted. See issues [#12](https://github.com/jwkunz/LANline/issues/12) and [#13](https://github.com/jwkunz/LANline/issues/13).

`POST /sstv/tx?mode=robot36`, in `sstv` mode with the radio running. It transmits
**FM** on the current frequency.

The body is **raw RGB bytes** (`Content-Type: application/octet-stream`): three
bytes per pixel, row by row, in exactly the size of the format. Resize your image
first.

| `mode` | Size | Body length | Time on air |
|---|---|---:|---:|
| `robot36` | 320 × 240 | 230,400 | 36 s |
| `martin2` | 320 × 256 | 245,760 | 58 s |
| `scottie2` | 320 × 256 | 245,760 | 71 s |
| `scottie1` | 320 × 256 | 245,760 | 110 s |
| `martin1` | 320 × 256 | 245,760 | 114 s |
| `pd120` | 640 × 496 | 952,320 | 126 s |
| `pd180` | 640 × 496 | 952,320 | 187 s |
| `scottiedx` | 320 × 256 | 245,760 | 270 s |

This sends a red-to-blue test pattern:

```python
width, height = 320, 240
pixels = bytearray()
for y in range(height):
    for x in range(width):
        shade = x * 255 // (width - 1)
        pixels += bytes((255 - shade, 0, shade))
radio.request("POST", "/sstv/tx?mode=robot36", bytes(pixels),
              content_type="application/octet-stream")
```

```json
{"transmitted": true, "mode": "Robot 36", "secs": 36.9, "bytes": 230400}
```

The reply comes immediately, while the picture is still being sent; `secs` is the
time it will take. Stopping the radio aborts a transmission, and the server never
sends one longer than 300 seconds. Gain and deviation come from `tx_gain_db` and
`tx_deviation_hz`.

## The transmit log

`GET /radio/tx/log` lists transmissions, newest first, kept until the server
restarts:

```json
[{"keyed_at": "2026-11-28T00:31:12Z", "client": "my-script", "mode": "ham",
  "tx_frequency_hz": 146340000, "offset_hz": -600000, "tone_hz": 100.0,
  "gain_db": 6.0, "released_at": "2026-11-28T00:31:19Z", "duration_ms": 6700}]
```

`released_at` is `null` when no `unkey` was received (the time limit ended it).
APRS, SSTV and spoken messages include a `detail` text.

## Common refusals

| Status | Meaning |
|---:|---|
| 403 | transmit is not enabled |
| 400 | wrong mode, or a bad body |
| 409 | the radio is not running (or is in the wrong mode for SSTV) |
| 503 | this radio cannot transmit |
