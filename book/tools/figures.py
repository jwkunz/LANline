#!/usr/bin/env python3
"""Draw the book's diagrams as SVG files. Standard library only.

    python3 book/tools/figures.py
"""
import math
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "src" / "images"
BLUE, ORANGE, GREY, INK = "#1f6feb", "#d9730d", "#8a8f98", "#1c2128"


def svg(name, width, height, body):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / name).write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" '
        f'width="{width}" font-family="system-ui, sans-serif" font-size="14" fill="{INK}">\n'
        f'<rect width="{width}" height="{height}" rx="8" fill="#ffffff"/>\n{body}\n</svg>\n',
        encoding="utf-8",
    )


def text(x, y, s, anchor="middle", color=INK, size=14):
    return f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" font-size="{size}">{s}</text>'


def line(x1, y1, x2, y2, color=GREY, width=1.5, dash=""):
    d = f' stroke-dasharray="{dash}"' if dash else ""
    return f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" stroke-width="{width}"{d}/>'


def trace(fn, x0, x1, ymid, amp, color=BLUE, steps=900):
    pts = []
    for i in range(steps + 1):
        t = i / steps
        pts.append(f"{x0 + (x1 - x0) * t:.1f},{ymid - amp * fn(t):.1f}")
    return f'<polyline points="{" ".join(pts)}" fill="none" stroke="{color}" stroke-width="2"/>'


def wavelength():
    b = [line(40, 110, 600, 110), trace(lambda t: math.sin(2 * math.pi * 3 * t), 40, 600, 110, 60)]
    p1, p2 = 40 + 560 / 12, 40 + 560 * 5 / 12  # two neighbouring crests
    b += [line(p1, 30, p1, 50, INK, 1, "4 3"), line(p2, 30, p2, 50, INK, 1, "4 3"),
          line(p1, 36, p2, 36, ORANGE, 2), text((p1 + p2) / 2, 28, "one wavelength", color=ORANGE),
          line(580, 110, 580, 50, ORANGE, 2), text(592, 84, "", "start"),
          text(566, 44, "amplitude", "end", ORANGE),
          text(320, 200, "distance (or time)  →", color=GREY)]
    svg("wavelength.svg", 640, 215, "\n".join(b))


def am_fm():
    message = lambda t: math.sin(2 * math.pi * 2 * t)
    am = lambda t: (1 + 0.7 * message(t)) / 1.7 * math.sin(2 * math.pi * 30 * t)
    # phase is the integral of the frequency, so the pitch follows the message
    fm = lambda t: math.sin(2 * math.pi * 30 * t - 9 * math.cos(2 * math.pi * 2 * t))
    b = []
    for y, label, fn, color in [(60, "Message (your voice)", message, ORANGE),
                                (165, "AM: strength follows the message", am, BLUE),
                                (270, "FM: frequency follows the message", fm, BLUE)]:
        b += [text(40, y - 42, label, "start"), line(40, y, 600, y),
              trace(fn, 40, 600, y, 32, color)]
    svg("am-fm.svg", 640, 320, "\n".join(b))


def iq():
    cx, cy, r = 170, 160, 110
    a = math.radians(40)
    px, py = cx + r * math.cos(a), cy - r * math.sin(a)
    b = [line(30, cy, 310, cy), line(cx, 25, cx, 295),
         f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="none" stroke="{GREY}" stroke-dasharray="4 4"/>',
         line(cx, cy, px, py, BLUE, 3), f'<circle cx="{px}" cy="{py}" r="6" fill="{BLUE}"/>',
         line(px, py, px, cy, ORANGE, 2, "5 3"), line(px, py, cx, py, ORANGE, 2, "5 3"),
         text(305, cy + 20, "I", "end"), text(cx + 14, 34, "Q", "start"),
         text(px + 12, py - 8, "one sample", "start", BLUE),
         text(360, 95, "Each sample is a pair of numbers, (I, Q).", "start"),
         text(360, 130, "Arrow length = signal strength", "start"),
         text(360, 160, "Arrow angle = phase", "start"),
         text(360, 190, "How fast it spins = frequency", "start"),
         text(360, 220, "Spin direction = above or below tuning", "start")]
    svg("iq.svg", 660, 320, "\n".join(b))


def network():
    def box(x, y, w, title, sub):
        return (f'<rect x="{x}" y="{y}" width="{w}" height="62" rx="8" fill="#eef4ff" stroke="{BLUE}"/>'
                + text(x + w / 2, y + 27, title) + text(x + w / 2, y + 47, sub, color=GREY, size=12))
    b = [box(20, 90, 120, "Antenna", "catches waves"),
         box(180, 90, 130, "SDR", "radio on USB"),
         box(360, 90, 150, "LANline server", "does the radio math"),
         box(610, 20, 140, "Laptop", "web browser"),
         box(610, 160, 140, "Phone", "Android app"),
         line(140, 121, 180, 121, INK, 2), line(310, 121, 360, 121, INK, 2),
         line(510, 105, 610, 51, ORANGE, 2.5), line(510, 138, 610, 191, ORANGE, 2.5),
         text(335, 80, "USB", color=GREY, size=12),
         text(560, 125, "home network", color=ORANGE)]
    svg("system.svg", 770, 245, "\n".join(b))


if __name__ == "__main__":
    wavelength()
    am_fm()
    iq()
    network()
    print(f"wrote figures to {OUT}")
