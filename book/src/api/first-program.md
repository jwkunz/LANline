# Your first program

The examples need **Python 3.8 or newer** and nothing else: no packages to
install. Windows users can get Python from
[python.org](https://www.python.org/downloads/) and type `py` where these pages
type `python3`.

## Get the examples

Download the repository (the green **Code** button on
[GitHub](https://github.com/jwkunz/LANline), then **Download ZIP**) and open the
`book/examples` folder in a terminal.

Tell the examples where your server is, if it is not on the same computer:

```sh
export LANLINE_URL=http://192.168.1.42:8730     # Linux and macOS
```

```powershell
$env:LANLINE_URL = "http://192.168.1.42:8730"   # Windows
```

For a `--tls` server use `https://`, and also set `LANLINE_INSECURE=1` to accept
its self-signed certificate.

## Say hello

```python
{{#include ../../examples/hello.py}}
```

```sh
python3 hello.py
```

```text
Server version: 2.8.0
Computer name:  shack
Radio:          HackRF One
Can do:         rx, webrtc, nbfm, wbfm, am, frs, ham, ...
```

## Make a sound (no radio needed)

This one changes the radio, so it opens a session. The `with` block creates it,
sends heartbeats in the background, and deletes it at the end, even if your
program fails.

```python
{{#include ../../examples/test_tone.py}}
```

Open the web page while it runs and you will hear the tone.

## The helper library

All the examples use one small file, `lanline.py`. Read it: it is the whole API
client.

```python
{{#include ../../examples/lanline.py}}
```

## If the examples say "needs a real radio"

You are talking to a demo server, or no radio was found. The test tone,
recording and picture examples work without one.
