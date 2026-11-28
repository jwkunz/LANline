# The server and its radios

None of the `GET` requests on this page needs a token.

## `GET /health`

Is the server running?

```json
{"status":"ok","uptime_s":1234.5,"version":"2.8.0"}
```

## `GET /server`

Who it is and what it can do.

```json
{
  "server_id": "c2441a95-e4df-44aa-927f-ea882fb3be94",
  "protocol_version": 1,
  "version": "2.8.0",
  "hostname": "shack",
  "instance_label": null,
  "fleet_url": null,
  "scheme": "http",
  "time": "2026-11-28T13:44:46.990Z",
  "ports": {"c2": 8730, "audio_out": 46677, "audio_in": 50394,
            "beast": 30005, "ais_nmea": 10110, "aprs": 10152},
  "capabilities": ["rx", "webrtc", "nbfm", "wbfm", "am", "frs", "ham"],
  "selected_device": {"id": "hackrf/0000...", "driver": "hackrf",
                      "label": "HackRF One", "tx_capable": true}
}
```

| Field | Meaning |
|---|---|
| `server_id` | changes each time the server restarts, unless pinned with `--server-id` |
| `ports` | `c2` is the web port; the last three are [data feeds](trackers.md#data-feeds), `0` if off |
| `capabilities` | what is available right now (the list above is shortened) |
| `selected_device` | the radio in use, or `null` |
| `instance_label`, `fleet_url` | set when run by the hypervisor |

Capabilities to check before offering a feature:

| Capability | Present when |
|---|---|
| `tx` | the selected radio can transmit |
| `ptt` | it can **and** the server has `--enable-tx` |
| `tts`, `stt` | speech features are built in and enabled |
| `flight-lookup`, `vessel-lookup` | internet lookups are enabled |

```python
if "ptt" not in Lanline().get("/server")["capabilities"]:
    print("This server cannot transmit.")
```

## `GET /devices`

Every radio SoapySDR can find. A demo server returns an empty list.

```json
[
  {"id": "hackrf/0000...", "driver": "hackrf", "label": "HackRF One",
   "serial": "0000...", "soapy_args": "driver=hackrf,serial=0000...",
   "tx_capable": true, "available": true}
]
```

## `GET /device`

The **selected** radio and what it can do, or `404` if none is selected.

```json
{
  "id": "hackrf/0000...", "driver": "hackrf", "label": "HackRF One",
  "serial": "0000...", "soapy_args": "driver=hackrf,serial=0000...",
  "status": "ready", "tx_capable": true,
  "rx": {
    "channels": 1,
    "antennas": ["TX/RX"],
    "frequency_ranges_hz":   [{"min": 1000000, "max": 6000000000, "step": 0}],
    "sample_rate_ranges_hz": [{"min": 1000000, "max": 20000000, "step": 0}],
    "bandwidth_ranges_hz":   [{"min": 1750000, "max": 28000000, "step": 0}],
    "gain_elements": [
      {"name": "AMP", "range_db": {"min": 0, "max": 14, "step": 14}},
      {"name": "LNA", "range_db": {"min": 0, "max": 40, "step": 8}},
      {"name": "VGA", "range_db": {"min": 0, "max": 62, "step": 2}}
    ],
    "overall_gain_range_db": {"min": 0, "max": 116, "step": 1},
    "has_agc": false, "has_dc_offset_mode": true, "has_iq_balance_mode": false,
    "has_frequency_correction": false, "sensors": [], "setting_info": []
  }
}
```

The numbers depend on your radio and its driver; ask your server. A **range** has
`min`, `max` and `step` (`0` means any value in between), and there may be
several. Use these to check a value before sending it.

`status` is `ready`, `busy`, `error` or `absent`.

## `PUT /device` (token needed)

Select a radio, by `id` or by SoapySDR filter:

```sh
curl -X PUT "$URL/api/v1/device" -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" -d '{"id": "rtlsdr/00000001"}'
```

```python
radio.put("/device", {"soapy_args": "driver=hackrf"})
```

The reply is the same as `GET /device`. Because settings differ between radios,
selecting one resets the antenna, gains, gain mode and bandwidth, and adjusts the
sample rate if the new radio cannot do the old one.

Errors: `409` while the radio is running (stop it first), `404` for an unknown
id.

## `GET /device/health`

```json
{"present": true, "status": "ready", "last_error": null,
 "samples_read": 184320000, "overruns": 0, "sensors": {}}
```
