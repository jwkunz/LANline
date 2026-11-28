# Endpoint reference

Paths are relative to `/api/v1`, except those marked *root*. **Token** means a
session token is required.

## Server and sessions

| Method | Path | Token | Chapter |
|---|---|:---:|---|
| GET | `/health` *root* | | [server](server-devices.md#get-health) |
| GET | `/server` | | [server](server-devices.md#get-server) |
| POST | `/sessions` | | [basics](basics.md#reading-is-open-changing-needs-a-token) |
| GET | `/sessions` | yes | [basics](basics.md#keeping-a-session-alive) |
| GET, DELETE | `/sessions/{id}` | yes | [basics](basics.md#keeping-a-session-alive) |
| POST | `/sessions/{id}/heartbeat` | yes | [basics](basics.md#keeping-a-session-alive) |

## Radios and tuning

| Method | Path | Token | Chapter |
|---|---|:---:|---|
| GET | `/devices` | | [devices](server-devices.md#get-devices) |
| GET | `/device` | | [devices](server-devices.md#get-device) |
| PUT | `/device` | yes | [devices](server-devices.md#put-device-token-needed) |
| GET | `/device/health` | | [devices](server-devices.md#get-devicehealth) |
| GET | `/modes` | | [modes](modes.md) |
| GET | `/presets` | | [radio](radio.md#presets) |
| POST | `/presets/{id}/apply` | yes | [radio](radio.md#presets) |
| GET | `/radio` | | [radio](radio.md) |
| PATCH | `/radio` | yes | [radio](radio.md#patch-radio) |
| POST | `/radio/start`, `/radio/stop` | yes | [radio](radio.md#start-and-stop) |
| GET | `/radio/status` | | [radio](radio.md#get-radiostatus) |

## Recording, scanning, speech

| Method | Path | Token | Chapter |
|---|---|:---:|---|
| POST | `/radio/record` | yes | [recording](recording-scanning.md#record-audio) |
| GET | `/radio/recording` | | [recording](recording-scanning.md#record-audio) |
| POST | `/radio/scan` | yes | [scanning](recording-scanning.md#scan-channels) |
| GET | `/radio/transcript`, `/radio/transcript.txt` | | [speech](voice-text.md#transcripts) |
| POST | `/radio/transcript/clear` | yes | [speech](voice-text.md#transcripts) |

## Decoded data

| Method | Path | Token | Chapter |
|---|---|:---:|---|
| GET | `/adsb/aircraft`, `/adsb/messages` | | [trackers](trackers.md) |
| GET | `/adsb/flight/{icao}` | | [lookups](trackers.md#looking-contacts-up-on-the-internet) |
| GET | `/ais/vessels`, `/ais/messages` | | [trackers](trackers.md) |
| GET | `/ais/vessel/{mmsi}` | | [lookups](trackers.md#looking-contacts-up-on-the-internet) |
| GET | `/aprs/stations`, `/aprs/packets` | | [trackers](trackers.md) |
| GET | `/sstv/status`, `/sstv/image` | | [pictures](images.md) |
| GET | `/apt/status`, `/apt/image` | | [pictures](images.md) |
| GET | `/analysis/status`, `/analysis/spectrum` | | [spectrum](spectrum.md) |
| POST | `/analysis/record` | yes | [spectrum](spectrum.md#recording-iq) |
| GET | `/analysis/recording` | | [spectrum](spectrum.md#recording-iq) |

## Transmitting

| Method | Path | Token | Chapter |
|---|---|:---:|---|
| POST | `/radio/tx/key`, `/radio/tx/unkey` | yes | [voice](transmit.md#push-to-talk-voice) |
| GET | `/radio/tx/log` | yes | [log](transmit.md#the-transmit-log) |
| POST | `/radio/tx/say` | yes | [speech](voice-text.md#speak-post-radiotxsay) |
| POST | `/aprs/tx` | yes | [APRS](transmit.md#send-an-aprs-packet) |
| POST | `/sstv/tx?mode=` | yes | [SSTV](transmit.md#send-an-sstv-picture) |

## Audio

| Method | Path | Token | Chapter |
|---|---|:---:|---|
| POST | `/sessions/{id}/audio/offer` | yes | [audio](audio.md) |
| POST | `/sessions/{id}/audio/ice` | yes | [audio](audio.md) |
| GET, DELETE | `/sessions/{id}/audio` | yes | [audio](audio.md) |

## Reserved

`GET`/`PATCH /radio/tx`, `POST /radio/tx/ptt` and
`/sessions/{id}/broadcast...` answer `501 not_implemented`.

## Web files (root, no token)

`/` and `/index.html` serve the web client. `/nwr-stations.json`,
`/fm-stations.json`, `/am-stations.json`, `/repeaters.json` and `/apt-tle.json`
serve the bundled station, repeater and satellite data, which your programs may
use too.
