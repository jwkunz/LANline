"""Scan the FRS channels and report each time the scanner stops on a signal."""

import time

from lanline import Lanline, run

# Channel number -> frequency in hertz.
FRS = {n: 462_562_500 + (n - 1) * 25_000 for n in range(1, 8)}
FRS.update({n: 467_562_500 + (n - 8) * 25_000 for n in range(8, 15)})
FRS.update({n: 462_550_000 + (n - 15) * 25_000 for n in range(15, 23)})


def main():
    channels = [{"frequency_hz": hz, "label": f"Channel {n}"} for n, hz in FRS.items()]
    with Lanline() as radio:
        radio.patch("/radio", {"mode": "frs", "frequency_hz": FRS[1]})
        radio.post("/radio/start")
        try:
            radio.post("/radio/scan", {"action": "start", "channels": channels})
            print("Scanning. Press Ctrl+C to stop.")
            was_parked = False
            while True:
                time.sleep(0.5)
                scan = radio.get("/radio/status")["scan"]
                if scan["parked"] and not was_parked:
                    print(time.strftime("%H:%M:%S"), "activity on", scan["label"])
                was_parked = scan["parked"]
        finally:
            radio.post("/radio/stop")


run(main)
