"""Save the picture from SSTV or APT mode as a PNG file.

    python3 save_picture.py sstv      # colour
    python3 save_picture.py apt       # grayscale
"""

import struct
import sys
import zlib

from lanline import Lanline, run


def write_png(path, width, height, pixels, channels):
    """Write raw pixels as a PNG: 4 channels = RGBA, 1 = grayscale."""

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    stride = width * channels
    # Each row of a PNG starts with a filter byte; 0 means "unfiltered".
    rows = b"".join(b"\x00" + pixels[y * stride:(y + 1) * stride] for y in range(height))
    color_type = {1: 0, 4: 6}[channels]
    header = struct.pack(">IIBBBBB", width, height, 8, color_type, 0, 0, 0)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
                + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "sstv"
    if mode not in ("sstv", "apt"):
        sys.exit("choose sstv or apt")
    data = Lanline().get(f"/{mode}/image")
    # Reply layout: width and height (4 bytes each, little-endian), then pixels.
    width, height = struct.unpack_from("<II", data, 0)
    if height == 0:
        print("No picture yet.")
        return
    channels = 4 if mode == "sstv" else 1
    write_png(f"{mode}.png", width, height, data[8:], channels)
    print(f"Saved {mode}.png ({width} x {height})")


run(main)
