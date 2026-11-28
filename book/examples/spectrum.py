"""Find the strongest signals in the slice of spectrum around a frequency.

    python3 spectrum.py 98.0       # centre frequency in MHz
"""

import struct
import sys
import time

from lanline import Lanline, run

HEADER = struct.Struct("<4sQddIffI")   # see the API guide for each field


def read_frame(data):
    magic, seq, center, span, bins, db_lo, db_hi, rows = HEADER.unpack_from(data, 0)
    if magic != b"LWF1":
        raise ValueError("not a LANline spectrum frame")
    levels = struct.unpack_from(f"<{bins}f", data, HEADER.size)
    return {"seq": seq, "center_hz": center, "span_hz": span, "levels": levels}


def main():
    center = float(sys.argv[1]) * 1e6 if len(sys.argv) > 1 else 98e6
    with Lanline() as radio:
        radio.patch("/radio", {"mode": "analysis", "frequency_hz": int(center)})
        radio.post("/radio/start")
        try:
            time.sleep(2)
            frame = read_frame(radio.request("GET", "/analysis/spectrum?max_rows=1"))
        finally:
            radio.post("/radio/stop")

    levels, span = frame["levels"], frame["span_hz"]
    bins = len(levels)
    start = frame["center_hz"] - span / 2
    found = []
    # Take peaks from strongest down, skipping any within 100 kHz of one already taken.
    for i in sorted(range(bins), key=lambda i: levels[i], reverse=True):
        freq = start + i * span / bins
        if all(abs(freq - other) > 100_000 for other, _ in found):
            found.append((freq, levels[i]))
        if len(found) == 5:
            break
    for freq, level in found:
        print(f"{freq / 1e6:10.3f} MHz  {level:7.1f} dB")


run(main)
