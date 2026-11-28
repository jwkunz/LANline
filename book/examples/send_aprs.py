"""Send one APRS text message. THIS TRANSMITS.

You need an amateur radio licence, a server started with --enable-tx, and a
radio that can transmit.

    python3 send_aprs.py YOURCALL-1 THEIRCALL-2 "Hello from LANline"
"""

import sys
import time

from lanline import Lanline, run


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    source, destination, text = sys.argv[1:]
    with Lanline() as radio:
        radio.patch("/radio", {"mode": "aprs", "frequency_hz": 144_390_000})
        radio.post("/radio/start")
        time.sleep(2)
        try:
            reply = radio.post("/aprs/tx", {
                "source": source, "message_to": destination, "message_text": text,
                "path": ["WIDE1-1"],
            })
            print("Sent:", reply["tnc2"])
            time.sleep(3)          # let the burst finish before stopping
        finally:
            radio.post("/radio/stop")


run(main)
