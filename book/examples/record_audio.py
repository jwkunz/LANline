"""Record ten seconds of whatever is playing and save it on this computer.

Start an audio mode first (in the web page, or with test_tone.py).
"""

import time

from lanline import Lanline, run

SECONDS = 10


def main():
    with Lanline() as radio:
        started_here = False
        if not radio.get("/radio")["running"]:
            radio.patch("/radio", {"mode": "debug_tone"})
            radio.post("/radio/start")
            started_here = True
            print("Nothing was playing, so the test tone was started.")
        try:
            radio.post("/radio/record", {"action": "start", "max_secs": SECONDS + 5})
            print(f"Recording for {SECONDS} seconds...")
            time.sleep(SECONDS)
            last = radio.post("/radio/record", {"action": "stop"})["last"]
            wav = radio.get("/radio/recording")
            with open("recording.wav", "wb") as f:
                f.write(wav)
            print(f"Saved recording.wav: {last['secs']:.1f} s, {len(wav)} bytes")
        finally:
            if started_here:
                radio.post("/radio/stop")


run(main)
