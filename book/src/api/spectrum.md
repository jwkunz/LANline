# Spectrum and IQ recording

In `analysis` mode the server measures the strength of every frequency across the
sample rate, centred on `frequency_hz`. There is no audio.

| Request | Token | Does |
|---|:---:|---|
| `GET /analysis/spectrum?since=0&max_rows=256` | | binary spectrum data |
| `GET /analysis/status` | | summary as JSON |
| `POST /analysis/record` | yes | start or stop recording raw IQ |
| `GET /analysis/recording` | | download the last recording |

## Status

```json
{"running": true, "center_hz": 100000000.0, "span_hz": 2000000.0,
 "n_bins": 4096, "seq": 5123, "rows_held": 2000,
 "recording": false, "last_recording": null}
```

## The spectrum frame

All numbers are little-endian.

| Field | Type | Meaning |
|---|---|---|
| magic | 4 bytes | the letters `LWF1` |
| `seq` | unsigned 64-bit | rows produced since the mode started |
| `center_hz` | 64-bit float | centre frequency |
| `span_hz` | 64-bit float | width (the sample rate) |
| `n_bins` | unsigned 32-bit | number of frequency steps |
| `db_lo`, `db_hi` | two 32-bit floats | scale of the waterfall bytes (−150 and +10) |
| `n_new_rows` | unsigned 32-bit | rows included below |
| average | `n_bins` 32-bit floats | smoothed spectrum, in dB |
| rows | `n_new_rows` × `n_bins` bytes | waterfall rows, oldest first |

Bin number `i` is at frequency:

> `center_hz − span_hz / 2 + i × span_hz / n_bins`

A waterfall byte `b` stands for `db_lo + (b / 255) × (db_hi − db_lo)` dB.

To follow the waterfall, pass the previous reply's `seq` as `since`. `max_rows`
limits how many rows come back (1 to 4000, default 256).

```python
{{#include ../../examples/spectrum.py}}
```

## Recording IQ

```python
radio.post("/analysis/record", {"action": "start", "max_secs": 10})
...
radio.post("/analysis/record", {"action": "stop"})
data = radio.get("/analysis/recording")
```

The file is a two-channel 16-bit WAV: I in one channel, Q in the other, at the
sample rate. GQRX, SDR# and SDRuno can replay it. `max_secs` is 1 to 600 (default
60). **At 2 Msps the file grows about 8 MB per second.**

`409` is returned if analysis mode is not running or a recording is already in
progress.
