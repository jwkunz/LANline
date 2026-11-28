"""Play the test tone and watch the server's meters. Works without a radio."""

import time

from lanline import Lanline, run


def main():
    with Lanline() as radio:
        radio.patch("/radio", {"mode": "debug_tone", "mode_params": {"tone_hz": 880}})
        radio.post("/radio/start")
        print("Playing an 880 Hz tone. Open the web page to hear it.")
        try:
            for _ in range(5):
                time.sleep(1)
                status = radio.get("/radio/status")
                print(f"level {status['dsp']['audio_level_dbfs']:6.1f} dBFS   "
                      f"frames sent {status['audio']['frames_sent']}")
        finally:
            radio.post("/radio/stop")


run(main)
