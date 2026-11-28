# Controlling the receiver

The server keeps one **radio configuration**: what to tune and how to process it.
Everyone connected shares it. If two programs change it, the last one wins.

| Request | Token | Does |
|---|:---:|---|
| `GET /radio` | | read the configuration |
| `PATCH /radio` | yes | change part of it |
| `POST /radio/start` | yes | start receiving |
| `POST /radio/stop` | yes | stop |
| `GET /radio/status` | | live meters |
| `GET /presets` | | list ready-made setups |
| `POST /presets/{id}/apply` | yes | copy a preset into the configuration |

## The configuration

```json
{
  "enabled": true,
  "running": false,
  "mode": "nbfm",
  "frequency_hz": 162550000,
  "tuner": {
    "device_id": null,
    "channel": 0,
    "antenna": null,
    "sample_rate_hz": 2000000.0,
    "bandwidth_hz": null,
    "lo_offset_hz": 250000.0,
    "gain_mode": "manual",
    "gain_db": null,
    "gain_elements_db": {},
    "freq_correction_ppm": 0.0,
    "dc_offset_correction": true,
    "iq_balance_correction": true,
    "device_settings": {}
  },
  "mode_params": {"deviation_hz": 5000.0, "squelch_db": -80.0},
  "audio": {"sample_rate_hz": 48000, "channels": 1,
            "opus_bitrate_bps": 24000, "frame_ms": 20}
}
```

(`mode_params` is shortened here; see [Modes](modes.md).)

### Tuner fields

| Field | Meaning |
|---|---|
| `device_id` | read only; use [`PUT /device`](server-devices.md#put-device-token-needed) |
| `channel` | receive channel number, usually 0 |
| `antenna` | an antenna name from `GET /device`, or `null` for the default |
| `sample_rate_hz` | width of spectrum captured |
| `bandwidth_hz` | the radio's own filter; `null` for automatic |
| `lo_offset_hz` | offset tuning that avoids the [centre spike](../primer/sdr.md#quirks-you-will-meet) |
| `gain_mode` | `manual`, or `agc` if the radio supports it |
| `gain_db` | one overall gain; if set, it takes priority |
| `gain_elements_db` | each gain stage by name, e.g. `{"LNA": 32, "VGA": 30}` |
| `freq_correction_ppm` | corrects the radio's [frequency error](../primer/sdr.md#quirks-you-will-meet) |
| `dc_offset_correction`, `iq_balance_correction` | automatic signal corrections |
| `device_settings` | raw SoapySDR settings, as text |

## `PATCH /radio`

Send **only what you want to change**. Nested objects are merged, so this adjusts
one gain stage and leaves the rest:

```sh
curl -X PATCH "$URL/api/v1/radio" -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"frequency_hz": 162400000, "tuner": {"gain_elements_db": {"LNA": 24}}}'
```

```python
radio.patch("/radio", {"frequency_hz": 162_400_000,
                       "tuner": {"gain_elements_db": {"LNA": 24}}})
```

The reply is the complete new configuration.

- `running` and `tuner.device_id` are ignored.
- `null` sets a field to empty; it does not delete it.
- Changing `mode` resets `mode_params` ([details](modes.md#rules-to-remember)).

### What is checked

Field names and [mode settings](modes.md) are always checked. With a radio
selected, the frequency, sample rate, channel, antenna, gain mode and gains are
also checked against it. A bad name or value returns `422` naming the field, and
**nothing** is changed:

```json
{"error": {"code": "invalid_parameter",
  "message": "10000 Hz outside the tunable range",
  "details": {"field": "frequency_hz",
              "allowed": [{"min": 1000000.0, "max": 6000000000.0, "step": 0.0}]}}}
```

With no radio selected, the checks against the radio are skipped.

### Live changes and restarts

While running, these apply **without interrupting the audio**: frequency, gains,
and the `mode_params` of the voice modes (`nbfm`, `wbfm`, `am`, `frs`, `ham`).

Changing the mode, sample rate, channel, antenna, offset, bandwidth, frequency
correction, corrections, device settings or audio settings, or the settings of a
non-voice mode, **restarts** processing: a short gap.

## Start and stop

```python
radio.post("/radio/start")
...
radio.post("/radio/stop")
```

Both reply with the configuration, and repeating either is harmless. Starting
without a ready radio returns `503`, except in `debug_tone` mode.

## `GET /radio/status`

Live measurements. Once a second is a sensible rate to ask.

```json
{
  "running": true, "mode": "nbfm", "frequency_hz": 162550000,
  "device_status": "ready",
  "dsp": {
    "rssi_dbfs": -41.2, "snr_db": 22.5, "squelch_open": true,
    "audio_level_dbfs": -18.0, "ctcss_tone_hz": null,
    "ctcss_scan_hz": null, "dcs_code": null, "sample_overruns": 0,
    "pipeline_latency_ms": 20.0, "tx_keyed": false
  },
  "audio": {"encoder": "opus", "bitrate_bps": 24000, "frames_sent": 54120,
            "sample_rate_hz": 48000, "channels": 1},
  "recording": {"active": false, "last": null},
  "scan": {"active": false, "parked": false, "frequency_hz": null,
           "label": null, "index": 0, "total": 0},
  "clients": 1,
  "time": "2026-11-28T13:45:00Z"
}
```

| Field | Meaning |
|---|---|
| `rssi_dbfs` | signal strength |
| `snr_db` | signal above noise |
| `squelch_open` | audio is being passed |
| `audio_level_dbfs` | loudness of the output |
| `ctcss_tone_hz` | your configured tone, while it is heard |
| `ctcss_scan_hz` | the standard tone currently on the air, whatever you configured |
| `dcs_code` | your configured code, while it is decoded |
| `sample_overruns` | samples lost; should stay near zero |
| `tx_keyed` | transmitting now |
| `transcribing` | present only with speech-to-text |
| `clients` | listeners receiving audio |

Measurements are `null` when the radio is stopped or the mode does not produce
them.

### Example: find the strongest weather channel

```python
{{#include ../../examples/weather_radio.py}}
```

## Presets

```sh
curl "$URL/api/v1/presets"
curl -X POST "$URL/api/v1/presets/noaa-khb29/apply" -H "Authorization: Bearer $TOKEN"
```

One preset is built in: `noaa-khb29`, a weather radio setup on 162.550 MHz.

Applying a preset is the same as sending its settings with `PATCH /radio`: they are
checked, and a running radio changes straight away. The preset's gain settings are
for a HackRF; any your radio cannot accept are left out, as is a sample rate it
does not support. If the radio cannot tune the frequency, you get `422` and nothing
changes.
