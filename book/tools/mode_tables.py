#!/usr/bin/env python3
"""Rewrite the settings tables in api/modes.md from a running server.

    python3 book/tools/mode_tables.py http://localhost:8730

Everything between the two GENERATED comments is replaced.
"""
import json
import sys
import urllib.request
from pathlib import Path

PAGE = Path(__file__).resolve().parent.parent / "src" / "api" / "modes.md"
START, END = "<!-- GENERATED: start -->", "<!-- GENERATED: end -->"
MEANING = {
    "deviation_hz": "how far the FM signal swings",
    "channel_bw_hz": "width of the channel filter",
    "deemphasis_us": "treble correction (75 in North America, 50 in much of the world, 0 off)",
    "audio_lpf_hz": "highest audio frequency kept",
    "squelch_db": "mute below this signal level",
    "noise_squelch": "mute when the audio is mostly hiss; smaller is stricter",
    "tx_mic_gain": "transmit: microphone boost",
    "ctcss_hz": "CTCSS tone required (0 = off)",
    "ctcss_squelch": "1 = mute without the tone, 0 = only report it",
    "dcs_code": "DCS code, e.g. 23 for D023 (0 = off; ignored if a CTCSS tone is set)",
    "dcs_invert": "1 = inverted DCS code",
    "dcs_squelch": "1 = mute without the code, 0 = only report it",
    "max_lines": "scan lines of picture to keep",
    "bfo_offset_hz": "SSB fine tuning",
    "slant_ppm": "straightens a tilted picture",
    "tx_gain_db": "transmit: radio gain",
    "tx_deviation_hz": "transmit: FM deviation",
    "reference_lat": "your latitude (0 and 0 = not set)",
    "reference_lon": "your longitude",
    "max_range_km": "ignore positions farther than this",
    "max_range_nm": "ignore positions farther than this (nautical miles)",
    "trail_seconds": "how much track history to keep",
    "forget_seconds": "drop a contact after this much silence",
    "fix_errors": "1 = repair single-bit errors",
    "fft_size": "number of frequency bins",
    "window": "0 Hann, 1 Blackman, 2 Blackman-Harris, 3 rectangular",
    "frame_rate_hz": "waterfall rows per second",
    "averaging": "smoothing of the spectrum line",
    "tone_hz": "test tone pitch",
    "level_dbfs": "test tone loudness",
}
ORDER = list(MEANING)


def fmt(x):
    return f"{x:g}" if abs(x) < 1e6 else str(int(x))


def main():
    url = (sys.argv[1] if len(sys.argv) > 1 else "http://localhost:8730").rstrip("/")
    modes = json.load(urllib.request.urlopen(url + "/api/v1/modes", timeout=10))
    out = []
    for mode in modes:
        out += [f"## `{mode['id']}`: {mode['name']}", ""]
        if mode["tx_capable"]:
            out += ["Can transmit.", ""]
        out += ["| Setting | Default | Allowed | Unit | Meaning |", "|---|---:|---|---|---|"]
        for key in sorted(mode["params"], key=lambda k: ORDER.index(k) if k in ORDER else 99):
            p = mode["params"][key]
            allowed = (", ".join(fmt(v) for v in p["enum"]) if "enum" in p
                       else f"{fmt(p['min'])} to {fmt(p['max'])}")
            out.append(f"| `{key}` | {fmt(p['default'])} | {allowed} | {p['unit']} | "
                       f"{MEANING.get(key, '')} |")
        out.append("")
    page = PAGE.read_text(encoding="utf-8")
    head, rest = page.split(START)
    tail = rest.split(END)[1]
    PAGE.write_text(head + START + "\n\n" + "\n".join(out) + "\n" + END + tail, encoding="utf-8")
    print(f"updated {PAGE}: {len(modes)} modes")


if __name__ == "__main__":
    main()
