"""Print a live table of nearby aircraft. Press Ctrl+C to stop.

    python3 aircraft.py 32.90 -80.04      # your latitude and longitude
"""

import sys
import time

from lanline import Lanline, run


def shown(value, pattern="{}"):
    """Format a value that may not have been received yet."""
    return "-" if value is None else pattern.format(value)


def main():
    params = {}
    if len(sys.argv) == 3:
        params = {"reference_lat": float(sys.argv[1]), "reference_lon": float(sys.argv[2])}
    with Lanline() as radio:
        radio.patch("/radio", {"mode": "adsb", "frequency_hz": 1_090_000_000,
                               "mode_params": params})
        radio.post("/radio/start")
        try:
            while True:
                time.sleep(5)
                data = radio.get("/adsb/aircraft")
                print(f"\n{data['aircraft_count']} aircraft, "
                      f"{data['message_rate']:.0f} messages per second")
                print(f"{'ICAO':8}{'Flight':10}{'Altitude':>10}{'Speed':>8}{'Distance':>10}")
                for a in data["aircraft"]:
                    print(f"{a['icao']:8}{shown(a['callsign']):10}"
                          f"{shown(a['altitude_ft'], '{} ft'):>10}"
                          f"{shown(a['ground_speed_kt'], '{:.0f} kt'):>8}"
                          f"{shown(a['distance_nm'], '{:.1f} NM'):>10}")
        finally:
            radio.post("/radio/stop")


run(main)
