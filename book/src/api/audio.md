# Live audio

Audio is delivered with [WebRTC](../primer/networking.md#webrtc) as **Opus**,
48 kHz. The simplest way to use it is a web browser, which has WebRTC built in.

| Request | Token | Does |
|---|:---:|---|
| `POST /sessions/{id}/audio/offer` | yes | exchange connection descriptions |
| `GET /sessions/{id}/audio` | yes | connection state |
| `DELETE /sessions/{id}/audio` | yes | disconnect (status 204) |
| `POST /sessions/{id}/audio/ice` | yes | accepted and ignored (202) |

## How a connection is made

1. Your program creates an **offer**, a text description in SDP form.
2. It waits until all its network addresses are gathered into the offer.
3. It posts `{"type": "offer", "sdp": "..."}`.
4. The server replies `{"type": "answer", "sdp": "..."}`.
5. Audio flows over UDP.

A second offer on the same session replaces the first connection. There are no
relay servers, so the listener must be able to reach the server directly on the
local network. An offer the server cannot read returns `400`, and leaves any
existing connection alone.

## State

```json
{"state": "connected", "ice_state": "completed", "dtls_state": "connected",
 "packets_sent": 54120, "bytes_sent": 3245210}
```

`state` is `idle`, `negotiating`, `connected`, `failed` or `closed`.

## A complete listener web page

Save this as `listen.html`, open it in a browser, enter your server's address and
press **Listen**. The radio must be running (try `test_tone.py`, or start it from
the LANline page).

```html
{{#include ../../examples/listen.html}}
```

## Sending microphone audio

For [push to talk](transmit.md#push-to-talk-voice), add a microphone track instead
of the receive-only line:

```javascript
const mic = await navigator.mediaDevices.getUserMedia({ audio: true });
pc.addTrack(mic.getAudioTracks()[0], mic);
```

Browsers allow the microphone only on `https://` or `localhost` pages.
