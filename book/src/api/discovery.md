# Finding servers on the network

## By name

Each server answers to `lanline.local` (change with `--mdns-name`) and announces
an `_lanline._tcp` service, so a browser needs no address.

## By beacon

Every second the server also sends a short **UDP broadcast** to port **50055**
containing JSON. Programs listen for it. (Web pages cannot receive UDP; the
Android app uses this.)

```json
{
  "magic": "LANLINE-BEACON", "protocol_version": 1,
  "server_id": "5f2b8b0e-...", "version": "2.8.0", "hostname": "shack",
  "advertised_host": "192.168.1.42",
  "ports": {"c2": 8730, "audio_out": 49213, "audio_in": 60731},
  "scheme": "http", "c2_base_url": "http://192.168.1.42:8730",
  "device": {"driver": "hackrf", "label": "HackRF One", "tx_capable": true},
  "capabilities": ["rx", "webrtc", "nbfm"],
  "timestamp": "2026-11-28T17:04:11Z"
}
```

(Shortened. The full list of fields is in the
[beacon protocol](https://github.com/jwkunz/LANline/blob/main/docs/beacon-protocol.md).)

Rules for listeners:

1. Ignore packets whose `magic` you do not know.
2. Identify each server by `server_id`.
3. Forget a server after about 5 seconds of silence.
4. Connect to `c2_base_url`.

`--no-beacon` and `--no-mdns` turn these off.

```python
{{#include ../../examples/find_servers.py}}
```

## Fleets

`lanline-hypervisor` sends one beacon per radio, plus a `LANLINE-FLEET-BEACON`
describing them all. It also serves the list over HTTP on port **8720**:

```sh
curl http://shack.local:8720/api/v1/fleet
```

Each entry in `radios` has `idx`, `label`, `server_id`, `c2_base_url`, `device`,
`running`, `restarts`, `pid`, `started_at` and `ports`. Control each radio through
its own `c2_base_url`, using a separate session for each.
