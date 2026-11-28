# Speech and text

LANline can **speak** text over the air and **write down** what it hears. Both are
optional and **not included in the downloads**: you build the server yourself.

## Building it

```sh
sudo apt install espeak-ng                 # the speech voice (macOS: brew install espeak-ng)
cd server
cargo build --release --features voice-text -p lanline-server
```

Speech-to-text uses a Whisper model stored on your computer:

```sh
pip install huggingface_hub
huggingface-cli download openai/whisper-base.en --local-dir ~/models/whisper-base.en
./target/release/lanline-server --stt --stt-model ~/models/whisper-base.en --tts --enable-tx
```

(See [Building locally](https://github.com/jwkunz/LANline#building-locally) for
the other build requirements.)

## Speak: `POST /radio/tx/say`

**Transmits.** Needs a token, `--enable-tx`, `--tts`, a voice mode, the radio
running, and a transmitting radio.

```json
{"text": "This is a test", "gain_db": 0}
```

```json
{"transmitted": true, "secs": 2.1, "text": "This is a test", "backend": "espeak-ng"}
```

A spoken message may last up to 30 seconds. `--tts-voice model.onnx` uses the
more natural [Piper](https://github.com/rhasspy/piper) voices.

## Transcripts

| Request | Token | Does |
|---|:---:|---|
| `GET /radio/transcript` | | recognised text, newest last |
| `GET /radio/transcript.txt` | | the same as a text file |
| `POST /radio/transcript/clear` | yes | empty it |

```json
{
  "count": 1,
  "segments": [{"time": "2026-11-28T22:40:11Z", "rssi_dbfs": -34.1, "secs": 4.2,
                "text": "meet at the north gate at three"}],
  "time": [2026, 332, 22, 40, 12, 0, 0, 0, 0]
}
```

Note that the top-level `time` is currently a list of numbers (year, day of year,
hour, ...) and not the usual text. Use the `time` inside each segment.

- In `frs` and `ham`, each transmission becomes one segment when it ends.
- In `nbfm`, `wbfm` and `am`, where the signal never stops, text arrives 20–30
  seconds behind.

```python
seen = 0
while True:
    segments = Lanline().get("/radio/transcript")["segments"]
    for s in segments[seen:]:
        print(s["time"], s["text"])
    seen = len(segments)
    time.sleep(5)
```

(This simple loop does not allow for old entries being dropped after 200.)

Recognition makes mistakes, especially with weak signals. Never rely on it for
safety information, and respect the privacy rules in
[the legal notes](https://github.com/jwkunz/LANline/blob/main/docs/legal.md).
