"""A small LANline client, using only Python's standard library.

    from lanline import Lanline

    with Lanline() as radio:
        radio.patch("/radio", {"mode": "debug_tone"})
        radio.post("/radio/start")

Settings come from environment variables, so the examples need no editing:

    LANLINE_URL       server address (default http://localhost:8730)
    LANLINE_INSECURE  set to 1 to accept a self-signed certificate (--tls)
"""

import json
import os
import ssl
import sys
import threading
import urllib.error
import urllib.request


class LanlineError(Exception):
    """The server refused a request, or could not be reached."""

    def __init__(self, status, code, message):
        super().__init__(f"{status} {code}: {message}")
        self.status = status
        self.code = code
        self.message = message


class Lanline:
    def __init__(self, url=None, name="python"):
        self.url = (url or os.environ.get("LANLINE_URL", "http://localhost:8730")).rstrip("/")
        self.name = name
        self.token = None
        self.session_id = None
        self._stop = threading.Event()
        self._ssl = None
        if os.environ.get("LANLINE_INSECURE") == "1":
            # Skips certificate checking. Only for your own server on your own network.
            self._ssl = ssl.create_default_context()
            self._ssl.check_hostname = False
            self._ssl.verify_mode = ssl.CERT_NONE

    # --- requests --------------------------------------------------------

    def request(self, method, path, body=None, content_type="application/json"):
        """Send one request. `path` is relative to /api/v1, e.g. "/radio".

        Returns decoded JSON, raw bytes for other content, or None if empty.
        """
        if path != "/health":
            path = "/api/v1" + path
        data = body
        if body is not None and not isinstance(body, bytes):
            data = json.dumps(body).encode()
        req = urllib.request.Request(self.url + path, data=data, method=method)
        if data is not None:
            req.add_header("Content-Type", content_type)
        if self.token:
            req.add_header("Authorization", "Bearer " + self.token)
        try:
            with urllib.request.urlopen(req, timeout=15, context=self._ssl) as response:
                raw = response.read()
                kind = response.headers.get("Content-Type", "")
        except urllib.error.HTTPError as err:
            text = err.read().decode(errors="replace")
            try:
                detail = json.loads(text)["error"]
                raise LanlineError(err.code, detail["code"], detail["message"]) from None
            except (ValueError, KeyError):
                raise LanlineError(err.code, "http_error", text or err.reason) from None
        except urllib.error.URLError as err:
            raise LanlineError(0, "unreachable", f"{self.url}: {err.reason}") from None
        if not raw:
            return None
        return json.loads(raw) if kind.startswith("application/json") else raw

    def get(self, path):
        return self.request("GET", path)

    def post(self, path, body=None):
        return self.request("POST", path, body)

    def patch(self, path, body):
        return self.request("PATCH", path, body)

    def put(self, path, body):
        return self.request("PUT", path, body)

    # --- sessions --------------------------------------------------------

    def open(self):
        """Create a session and keep it alive in the background."""
        reply = self.post("/sessions", {"client": {"name": self.name}})
        self.token = reply["token"]
        self.session_id = reply["session_id"]
        self._stop.clear()
        threading.Thread(
            target=self._heartbeat, args=(reply["heartbeat_interval_s"],), daemon=True
        ).start()
        return self

    def _heartbeat(self, every):
        while not self._stop.wait(every):
            try:
                self.post(f"/sessions/{self.session_id}/heartbeat")
            except LanlineError as err:
                print(f"heartbeat failed: {err}", file=sys.stderr)

    def close(self):
        """End the session. The server allows only a few at once, so do this."""
        self._stop.set()
        if self.session_id:
            try:
                self.request("DELETE", f"/sessions/{self.session_id}")
            except LanlineError:
                pass
        self.token = self.session_id = None

    def __enter__(self):
        return self.open()

    def __exit__(self, *exc):
        self.close()


def run(main):
    """Run an example, turning errors into a short, readable message."""
    try:
        main()
    except LanlineError as err:
        print(f"LANline said no: {err}", file=sys.stderr)
        if err.code == "device_unavailable":
            print("This example needs a real radio and a -radio server build.", file=sys.stderr)
            sys.exit(2)
        sys.exit(1)
    except KeyboardInterrupt:
        print()
