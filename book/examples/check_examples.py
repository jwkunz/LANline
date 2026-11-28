"""Run the examples against a demo server and report which behave.

Builds nothing. Pass the server binary, or build it first:

    cargo build --manifest-path server/Cargo.toml --no-default-features -p lanline-server
    python3 book/examples/check_examples.py [path/to/lanline-server]
"""

import os
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
PORT = 18732
URL = f"http://127.0.0.1:{PORT}"

# script, arguments, expected exit status (2 = "needs a real radio")
CASES = [
    ("hello.py", [], 0),
    ("test_tone.py", [], 0),
    ("record_audio.py", [], 0),
    ("save_picture.py", ["sstv"], 0),
    ("save_picture.py", ["apt"], 0),
    ("weather_radio.py", [], 2),
    ("aircraft.py", [], 2),
    ("scan_frs.py", [], 2),
    ("spectrum.py", ["98.0"], 2),
    ("send_aprs.py", ["N0CALL-1", "N0CALL-2", "test"], 2),
]


def find_server():
    if len(sys.argv) > 1:
        return Path(sys.argv[1]).resolve()
    exe = "lanline-server.exe" if os.name == "nt" else "lanline-server"
    for profile in ("debug", "release"):
        path = ROOT / "server" / "target" / profile / exe
        if path.exists():
            return path
    sys.exit("no server binary found; build it or pass its path")


def main():
    binary = find_server()
    env = dict(os.environ, LANLINE_URL=URL, PYTHONDONTWRITEBYTECODE="1")
    failures = 0
    with tempfile.TemporaryDirectory() as work:
        server = subprocess.Popen(
            [str(binary), "--bind", "127.0.0.1", "--c2-port", str(PORT), "--no-mdns",
             "--no-beacon", "--beast-port", "0", "--ais-nmea-port", "0", "--aprs-port", "0"],
            cwd=work, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        try:
            for _ in range(100):
                try:
                    urllib.request.urlopen(URL + "/health", timeout=1).read()
                    break
                except OSError:
                    time.sleep(0.2)
            else:
                sys.exit("the server did not start")
            cases = CASES + [("aprs_feed.py", [], 0)]
            for script, args, expected in cases:
                result = subprocess.run(
                    [sys.executable, str(HERE / script), *args], cwd=work, env=env,
                    capture_output=True, text=True, timeout=60,
                )
                ok = result.returncode == expected
                failures += not ok
                print(f"{'ok  ' if ok else 'FAIL'} {script} {' '.join(args)} (exit {result.returncode})")
                if not ok:
                    print(result.stdout + result.stderr)
        finally:
            server.terminate()
            server.wait(timeout=10)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
