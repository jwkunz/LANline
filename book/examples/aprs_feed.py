"""Log APRS packets from the server's TCP feed to a file.

Start APRS mode first (in the web page). This reads the raw feed, not the REST
API, so it needs no session.

    python3 aprs_feed.py [server-name-or-address]
"""

import socket
import sys
from datetime import datetime
from urllib.parse import urlparse

from lanline import Lanline, run


def main():
    api = Lanline()
    port = api.get("/server")["ports"]["aprs"]
    if port == 0:
        print("The APRS feed is switched off on this server (--aprs-port 0).")
        return
    host = sys.argv[1] if len(sys.argv) > 1 else urlparse(api.url).hostname
    print(f"Listening to {host}:{port}. Press Ctrl+C to stop.")
    with socket.create_connection((host, port), timeout=10) as feed, \
            open("aprs.log", "a", encoding="utf-8") as log:
        feed.settimeout(None)
        for line in feed.makefile("r", encoding="utf-8", errors="replace"):
            entry = f"{datetime.now().isoformat(timespec='seconds')} {line.strip()}"
            print(entry)
            print(entry, file=log, flush=True)


run(main)
