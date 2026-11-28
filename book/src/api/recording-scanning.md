# Recording and scanning

## Record audio

The server can save what you hear as a 48 kHz, mono, 16-bit WAV file. It works in
the voice modes and `debug_tone`, while the radio is running.

| Request | Token | Body |
|---|:---:|---|
| `POST /radio/record` | yes | `{"action": "start", "max_secs": 300}` or `{"action": "stop"}` |
| `GET /radio/recording` | | downloads the last finished file |

`max_secs` is 1 to 3600 (default 300).

Start replies:

```json
{"active": true, "max_secs": 300.0, "sample_rate_hz": 48000,
 "filename": "lanline-audio-nbfm-162.5500MHz-20261128T134447Z.wav",
 "path": "./lanline-audio-nbfm-162.5500MHz-20261128T134447Z.wav"}
```

Stop replies with details of the file:

```json
{"active": false, "last": {"filename": "lanline-audio-....wav", "path": "./...",
 "bytes": 115244, "secs": 1.2, "sample_rate_hz": 48000,
 "mode": "nbfm", "frequency_hz": 162550000}}
```

A recording also ends by itself at the time limit, or when processing restarts
(changing mode, stopping the radio). Files stay on the server, in the `--iq-dir`
folder.

Errors: `409` if the radio is not running an audio mode, if a recording is already
running, or if you try to download during one. `404` if there is no recording.

```python
{{#include ../../examples/record_audio.py}}
```

## Scan channels

The server can step through a list of channels and **stop on** any with a signal,
much faster than your program could by changing the frequency itself.

`POST /radio/scan` (token needed), in a voice mode while running:

```json
{
  "action": "start",
  "channels": [{"frequency_hz": 462562500, "label": "Channel 1"},
               {"frequency_hz": 462587500, "label": "Channel 2"}],
  "range": {"lo_hz": 462550000, "hi_hz": 462725000, "step_hz": 25000},
  "dwell_ms": 150,
  "hang_ms": 2500,
  "rssi_gate_dbfs": -75
}
```

Give `channels`, `range`, or both.

| Field | Default | Meaning |
|---|---:|---|
| `dwell_ms` | 150 | time spent checking each channel (30 – 5000) |
| `hang_ms` | 2500 | time to stay after the signal stops (0 – 30000) |
| `rssi_gate_dbfs` | −75 | minimum strength to stop on |

At most 4,000 channels. The reply is `{"scanning": true, "channels": 22}`. Stop
with `{"action": "stop"}`; changing the frequency also stops a scan.

Follow progress in `GET /radio/status`:

```json
"scan": {"active": true, "parked": true, "frequency_hz": 462562500,
         "label": "Channel 1", "index": 0, "total": 22}
```

While scanning, use `scan.frequency_hz`; the top-level `frequency_hz` is the old
setting.

The scanner uses signal level only. It does not wait for CTCSS or DCS.

```python
{{#include ../../examples/scan_frs.py}}
```
