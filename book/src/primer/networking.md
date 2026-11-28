# Networks

LANline's radio can sit in one room while you listen in another. That works
because of your **local area network (LAN)**: the Wi-Fi and cables that connect
the devices in your home.

## Addresses and ports

- Every device on the network has an **IP address**, such as `192.168.1.42`.
  It identifies the machine.
- A machine runs many services at once. A **port number** picks one. LANline's
  main port is **8730**.

Together they make `192.168.1.42:8730`: "port 8730 on that machine".

Two special addresses: `localhost` (or `127.0.0.1`) means "this same
computer", and a **broadcast** address reaches every device on the LAN at once.

## Names

Numbers are hard to remember and can change. **mDNS** (multicast DNS) lets a
device answer to a name ending in `.local`. A LANline server answers to
`lanline.local`, so `http://lanline.local:8730/` usually works. Some networks
and some older devices do not support it; use the IP address then.

## TCP and UDP

| | TCP | UDP |
|---|---|---|
| Behaviour | confirms delivery, resends lost pieces | sends and forgets |
| Good for | web pages, commands, files | live audio, announcements |
| LANline uses it for | the web page, the API, data feeds | audio, the discovery beacon |

For live audio a late packet is useless, so UDP's "never wait" approach is
better.

## HTTP: asking and answering

The web, and LANline's API, use **HTTP**. A *client* sends a request, a
*server* sends a response.

A request has a **method** and a **path**:

| Method | Meaning |
|---|---|
| `GET` | show me something |
| `POST` | create something, or do an action |
| `PUT` | replace something |
| `PATCH` | change part of something |
| `DELETE` | remove something |

A response starts with a **status code**: 200s mean success, 400s mean the
request had a problem, 500s mean the server did.

## JSON

The API exchanges data as **JSON**, a plain-text format that people and programs
can both read:

```json
{
  "mode": "nbfm",
  "frequency_hz": 162550000,
  "mode_params": { "squelch_db": -80 }
}
```

Curly braces hold named values; square brackets hold lists.

## HTTPS and certificates

**HTTPS** is HTTP with encryption. The server proves its identity with a
**certificate**. Public websites get theirs from trusted authorities. A server
on your LAN makes its own (**self-signed**), so browsers warn you the first
time. That warning is expected for your own LANline server; accept it only for
a machine you recognize.

Browsers only allow the microphone, camera and location on "secure" pages:
HTTPS, or `localhost`. That is why LANline offers `--tls`.

## WebRTC

**WebRTC** is the technology behind video calls in a browser. LANline uses it to
stream audio with very little delay. The two sides first exchange a text
description of the connection (called **SDP**) over HTTP, then audio flows over
UDP, encrypted, compressed with the **Opus** codec.

## Staying safe

LANline is designed for a network you trust. **Anyone who can reach the server
can control the radio**, including transmitting if you enabled it. Therefore:

- Do not forward LANline's ports through your router to the internet.
- For remote access, use a VPN into your home network.
- Leave transmit off unless you need it.
