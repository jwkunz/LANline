# Aircraft, ships and APRS

Three modes produce lists of **contacts** instead of audio. Start the mode, then
read its lists. Reading needs no token. When another mode is running, the lists
are not updated.

| Mode | Contacts | Raw messages |
|---|---|---|
| `adsb` | `GET /adsb/aircraft` | `GET /adsb/messages` |
| `ais` | `GET /ais/vessels` | `GET /ais/messages` |
| `aprs` | `GET /aprs/stations` | `GET /aprs/packets` |

Send your position in `mode_params` (`reference_lat`, `reference_lon`) to get
distance and bearing. Positions beyond the range limit are ignored.

In every list, a field is `null` until a message supplies it, so **always check
before using it**. Positioned contacts come first, nearest first. `trail` is a
list of recent `[latitude, longitude]` points.

## Aircraft: `GET /adsb/aircraft`

```json
{
  "time": "2026-11-28T12:09:41Z", "mode": "adsb", "running": true,
  "receiver": [32.8986, -80.0405],
  "messages": 39421, "message_rate": 8.4,
  "aircraft_count": 7, "with_position": 7,
  "aircraft": [{
    "icao": "ad6d03", "callsign": "SWA3451", "category": "A3",
    "altitude_ft": 36875, "lat": 32.771, "lon": -80.05,
    "ground_speed_kt": 459.0, "track_deg": 205.0, "vertical_rate_fpm": -64,
    "rssi_dbfs": -3.1, "messages": 214, "age_s": 0.4, "pos_age_s": 0.9,
    "distance_nm": 8.1, "bearing_deg": 188.0,
    "trail": [[32.79, -80.04], [32.78, -80.045]]
  }]
}
```

`age_s` is seconds since the last message. `GET /adsb/messages` returns recent raw
frames as hexadecimal text:
`{"time": "...", "count": 512, "messages": ["8dad6d03...", "..."]}`.

```python
{{#include ../../examples/aircraft.py}}
```

## Ships: `GET /ais/vessels`

The same shape, with `vessel_count` and `vessels`:

```json
{
  "mmsi": 366999712, "name": "HARBOR PILOT", "callsign": null,
  "ship_type": 50, "ship_type_label": "Pilot", "imo": null,
  "nav_status": 0, "nav_status_label": "under way (engine)",
  "class_b": false, "aid": false,
  "lat": 32.751, "lon": -79.905, "sog_kt": 11.4, "cog_deg": 118.0,
  "heading_deg": 120.0, "length_m": 27, "beam_m": 7, "draught_m": 2.8,
  "destination": "CHARLESTON", "rssi_dbfs": -18.1, "messages": 42,
  "age_s": 1.2, "pos_age_s": 1.2, "distance_nm": 8.4, "bearing_deg": 121.0,
  "trail": [[32.76, -79.92]]
}
```

`sog_kt` is speed and `cog_deg` direction over ground; `aid` marks navigation
aids such as buoys. `GET /ais/messages` returns
`{"time", "count", "sentences": ["!AIVDM,..."]}`.

## APRS: `GET /aprs/stations`

The same shape, with `packets`, `packet_rate`, `station_count` and `stations`.
Distances are in kilometres.

```json
{
  "call": "N0CALL-9", "lat": 29.6421, "lon": -82.3512,
  "course_deg": 118.0, "speed_kt": 34.0, "altitude_ft": 154.0,
  "symbol": "/>", "comment": "mobile", "last_message": null,
  "path": ["WIDE1-1", "WIDE2-1"], "rssi_dbfs": -12.4, "packets": 37,
  "age_s": 4.1, "pos_age_s": 4.1, "distance_km": 2.3, "bearing_deg": 201.0,
  "trail": [[29.641, -82.35]]
}
```

`GET /aprs/packets` returns `{"time", "count", "packets": [...]}`, each a
[TNC2 line](../primer/data.md#aprs-radio-amateurs). To send packets, see
[Transmitting from code](transmit.md).

## Data feeds

Each tracker also streams raw data over plain TCP, in formats other programs
already understand. No token or session is involved. Port numbers are in
`GET /server`; `0` means disabled.

| Mode | Port | Format | Works with | Option |
|---|---:|---|---|---|
| ADS-B | 30005 | Beast (binary) | readsb, tar1090, Virtual Radar Server | `--beast-port` |
| AIS | 10110 | AIVDM text lines | OpenCPN, AIS-catcher | `--ais-nmea-port` |
| APRS | 10152 | TNC2 text lines | Xastir, YAAC, APRS-IS gateways | `--aprs-port` |

```python
{{#include ../../examples/aprs_feed.py}}
```

**Beast format**, for the curious: each frame is `0x1A`, a type byte (`0x32` for
a short frame, `0x33` for a long one), a 6-byte timestamp counting at 12 MHz, a
signal byte, then the Mode S frame. Any `0x1A` inside the data is doubled.

## Looking contacts up on the internet

| Request | Looks up |
|---|---|
| `GET /adsb/flight/{icao}?callsign=SWA3451` | registration, type, owner and route (adsbdb.com) |
| `GET /ais/vessel/{mmsi}` | flag, size, year built, photo (vesselfinder.com) |

```json
{"available": true, "registration": "N12345", "aircraft_type": "737-800",
 "icao_type": "B738", "manufacturer": "Boeing", "owner": "Example Airlines",
 "owner_country": "United States", "airline": "Example",
 "route": {"origin": {"city": "Atlanta", "iata": "ATL", "icao": "KATL"},
           "destination": {"city": "Boston", "iata": "BOS", "icao": "KBOS"}}}
```

A ship reply may include `name`, `ship_type`, `flag`, `flag_iso`, `imo`,
`gross_tonnage`, `deadweight_t`, `year_built`, `length_m`, `beam_m`,
`draught_m`, `destination`, `eta` and `photo_url`.

These always answer with status 200. When there is nothing to show:

```json
{"available": false, "reason": "unknown"}
```

`reason` is `disabled`, `offline`, `unknown`, or `pending` (ask again shortly).
All other fields are optional.

**Privacy:** these requests tell an outside service which aircraft or ships you
hear. `--flight-lookup false` turns them off.
