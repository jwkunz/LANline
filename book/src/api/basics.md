# How the API works

Everything the web page does, your own program can do, through the **API**: a set
of web requests the server understands. New to HTTP and JSON? Read
[Networks](../primer/networking.md) first.

## The address

All requests go to the server's web port, 8730 unless you changed it:

```text
http://lanline.local:8730/api/v1/...
```

Paths in this guide are relative to `/api/v1`, so `/radio` means
`http://<server>:8730/api/v1/radio`. The one exception is `/health`, which sits at
the top.

## Trying requests with curl

`curl` is a command-line tool for sending web requests. Set the address once:

```sh
URL=http://localhost:8730
curl "$URL/health"
```

```json
{"status":"ok","uptime_s":12.5,"version":"2.8.0"}
```

**On Windows**, type `curl.exe` (in PowerShell, plain `curl` means something
else) and use `$URL = "http://localhost:8730"`. Sending JSON from PowerShell is
awkward because of quoting, so the Python examples are easier there.

**With `--tls`**, use `https://` and add `-k` to accept your server's
self-signed certificate.

## Reading is open, changing needs a token

Most **`GET`** requests need nothing. Requests that **change** something need a
**session token**. (Two reads also need one: the session list and the transmit
log.)

Create a session:

```sh
curl -X POST "$URL/api/v1/sessions" \
  -H "Content-Type: application/json" \
  -d '{"client": {"name": "my-script"}}'
```

```json
{
  "session_id": "1065658d-547b-4c54-b40d-93088eef13ed",
  "token": "s_9077afeac4820e569d58a6b8daecb1d7c50656793f6ce09e",
  "heartbeat_interval_s": 15,
  "expires_in_s": 45
}
```

Send the token with later requests in an `Authorization` header:

```sh
TOKEN=s_9077...          # paste yours
curl -X POST "$URL/api/v1/radio/start" -H "Authorization: Bearer $TOKEN"
```

## Keeping a session alive

A session **expires after 45 seconds** unless you send a **heartbeat**. Only the
heartbeat extends it; other requests do not.

| Request | Does |
|---|---|
| `POST /sessions/{id}/heartbeat` | restart the 45-second clock; replies `{"expires_in_s": 45}` |
| `DELETE /sessions/{id}` | end the session now (reply: status 204, no body) |
| `GET /sessions/{id}` | describe your session |
| `GET /sessions` | list all sessions (tokens are never shown) |

A session may only look at or change **itself**; asking about another one returns
404.

The server allows **8 sessions at once** by default (`--max-sessions`). Delete
yours when you finish, or your scripts will eventually be refused with
`429 too_many_sessions` until old ones expire.

A token is not a password: anyone on the network can ask for one. See
[Staying safe](../primer/networking.md#staying-safe).

## Errors

A failed request has a status code of 400 or more and usually a body like this:

```json
{
  "error": {
    "code": "invalid_parameter",
    "message": "unknown mode `banana`",
    "details": { "field": "mode", "allowed": ["nbfm", "wbfm", "am"] }
  }
}
```

| Status | `code` | Meaning | Usual fix |
|---:|---|---|---|
| 400 | `bad_request` | the request is the wrong shape, or not valid in this mode | check the body and mode |
| 401 | `unauthorized` | missing, wrong or expired token | create a session; send heartbeats |
| 403 | `forbidden` | the server does not allow this | e.g. start with `--enable-tx` |
| 404 | `not_found` | no such thing | check the id or path |
| 409 | `conflict` | not possible right now | start or stop the radio first |
| 415 | `unsupported_media_type` | the body was not declared as JSON | send `Content-Type: application/json` |
| 422 | `invalid_parameter` | a name or value is not acceptable | read `message` and `details` |
| 429 | `too_many_sessions` | session limit reached | delete unused sessions |
| 500 | `internal` | something broke in the server | check the server's messages |
| 501 | `not_implemented` | reserved for the future | |
| 503 | `device_unavailable` | no usable radio | connect or select one |

A few mistakes get a plain-text or empty reply instead: a malformed session id or
query string, and a method a path does not support (405).

## Conventions

- Frequencies are whole numbers of **hertz**: 162.550 MHz is `162550000`.
- Gains are in **dB**.
- Times are UTC text such as `2026-11-28T13:44:46Z`.
- Send `Content-Type: application/json` with every JSON body.
- A value that is not yet known is `null`.

Next: [Your first program](first-program.md).
