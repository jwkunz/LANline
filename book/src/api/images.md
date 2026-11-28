# Pictures: SSTV and APT

Reading pictures needs no token. Run the `sstv` or `apt` mode to produce them.

## SSTV status: `GET /sstv/status`

```json
{"width": 320, "height": 256, "mode": "Scottie 1", "line": 148,
 "frames": 1, "snr_db": 18.3, "locked": true}
```

`locked` means a picture is arriving; `line` is the row being painted; `frames`
counts completed pictures.

## APT status: `GET /apt/status`

```json
{"width": 1818, "height": 214, "lines": 214, "sync_quality": 8.4}
```

`sync_quality` measures how clearly line markers are found: noise stays below
about 4, a real signal reaches 6 or more. Remember that the APT satellites
[have been retired](../primer/pictures.md#apt-weather-satellite-pictures).

## Downloading the picture

`GET /sstv/image` and `GET /apt/image` return **raw pixels**, not a PNG:

| Bytes | Contents |
|---|---|
| 0 – 3 | width, unsigned 32-bit, little-endian |
| 4 – 7 | height, the same format |
| 8 onward | pixels, row by row from the top |

| Image | Bytes per pixel |
|---|---|
| SSTV | 4: red, green, blue, alpha. Rows not yet received are transparent |
| APT | 1: grey level. Columns 0–908 are one channel, 909–1817 the other |

This program converts either to a PNG file:

```python
{{#include ../../examples/save_picture.py}}
```

Pictures live in memory. Stopping and starting the radio begins a new one, so save
what you want to keep.

To send a picture, see [Transmitting from code](transmit.md#send-an-sstv-picture).
