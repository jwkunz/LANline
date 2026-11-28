"""Tune the seven NOAA Weather Radio channels and report which is strongest."""

import time

from lanline import Lanline, run

CHANNELS_HZ = [162_400_000, 162_425_000, 162_450_000, 162_475_000,
               162_500_000, 162_525_000, 162_550_000]


def main():
    with Lanline() as radio:
        radio.patch("/radio", {"mode": "nbfm", "frequency_hz": CHANNELS_HZ[0]})
        radio.post("/radio/start")
        results = []
        for freq in CHANNELS_HZ:
            radio.patch("/radio", {"frequency_hz": freq})
            time.sleep(1.0)                      # let the meters settle
            dsp = radio.get("/radio/status")["dsp"]
            strength = dsp["rssi_dbfs"]
            if strength is None:
                continue
            results.append((strength, freq))
            print(f"{freq / 1e6:.3f} MHz  {strength:6.1f} dBFS  "
                  f"{'open' if dsp['squelch_open'] else 'quiet'}")
        if results:
            _, best = max(results)
            radio.patch("/radio", {"frequency_hz": best})
            print(f"Strongest: {best / 1e6:.3f} MHz. Left playing there.")


run(main)
