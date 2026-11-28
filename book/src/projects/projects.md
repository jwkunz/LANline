# Projects to try

Each builds on the [examples](../api/first-program.md). Start with the ones that
work on a demo server.

## Starter (no radio needed)

1. **Musical tones.** Change `tone_hz` in a loop to play a short tune.
   *Learn:* sessions and `PATCH /radio`. *Hint:* middle C is 262 Hz.
2. **Dashboard.** Print `GET /radio/status` once a second as a bar graph made of
   `#` characters. *Learn:* reading JSON, handling `null`.
3. **Server finder.** Extend `find_servers.py` to open the first server's page
   with Python's `webbrowser` module. *Learn:* UDP and discovery.

## Receiving

4. **Signal logger.** Record weather radio's signal strength every minute to a
   CSV file and graph it in a spreadsheet. Does it change with the weather or
   time of day? *Learn:* dBFS, propagation.
5. **Antenna test.** Measure signal strength for several antennas or positions,
   keeping the gain fixed. Which wins, and by how many dB?
6. **Aircraft range map.** Save every position from `/adsb/aircraft` and plot the
   farthest in each direction. Buildings and hills will appear in the outline.
7. **Overhead alert.** Print a message when an aircraft comes within 3 nautical
   miles. *Hint:* `distance_nm`.
8. **Ship diary.** Note each new `mmsi`, with name and time.
9. **Band survey.** Step `analysis` mode across a range, one slice at a time, and
   list the busy frequencies. *Learn:* FFT, sample rate.
10. **Recorder on activity.** Watch `squelch_open` and record only while a
    channel is busy. Check your local rules about recording.
11. **Space Station pictures.** During an announced ISS SSTV event, receive on
    145.800 MHz FM and save each picture when `frames` increases.

## For licensed amateurs

12. **Position beacon.** Send your position by APRS every ten minutes at low
    power, with your callsign.
13. **Two-radio chat.** Run two radios with the hypervisor and exchange APRS
    messages between them.

## A pattern to follow

```python
import csv
import time

from lanline import Lanline, run


def main():
    with Lanline() as radio, open("signal.csv", "a", newline="") as f:
        log = csv.writer(f)
        radio.patch("/radio", {"mode": "nbfm", "frequency_hz": 162_550_000})
        radio.post("/radio/start")
        while True:
            dsp = radio.get("/radio/status")["dsp"]
            log.writerow([time.strftime("%F %T"), dsp["rssi_dbfs"], dsp["snr_db"]])
            f.flush()
            time.sleep(60)


run(main)
```

## Being a good neighbour

- Ask for data about once a second, not in a tight loop.
- Remember that everyone shares one radio: your script retunes it for all.
- Delete your session when finished.
- Do not publish recordings or transcripts of private conversations.
