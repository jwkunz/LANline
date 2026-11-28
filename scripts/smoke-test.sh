#!/usr/bin/env bash
# Start a built server with the 440 Hz test tone (no radio needed), check that
# it answers over HTTP and serves the web client, then stop it.
#
#     scripts/smoke-test.sh path/to/lanline-server[.exe]
set -euo pipefail

bin="${1:?usage: smoke-test.sh path/to/lanline-server}"
port=18730
base="http://127.0.0.1:$port"
log="$(mktemp)"

"$bin" --version
"$bin" --debug-tone --bind 127.0.0.1 --c2-port "$port" --no-mdns --no-beacon \
    --beast-port 0 --ais-nmea-port 0 --aprs-port 0 >"$log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT

for _ in $(seq 1 60); do
    if curl -fsS "$base/health" >/dev/null 2>&1; then
        curl -fsS "$base/health"; echo
        # Changing the radio needs a session token.
        token="$(curl -fsS -X POST "$base/api/v1/sessions" -H 'Content-Type: application/json' -d '{}' \
            | sed -E 's/.*"token":"([^"]+)".*/\1/')"
        curl -fsS -X POST "$base/api/v1/radio/start" -H "Authorization: Bearer $token" >/dev/null
        curl -fsS "$base/api/v1/radio/status"; echo
        # The real web client, not the "bundle was not built" placeholder.
        page="$(curl -fsS "$base/")"
        case "$page" in
            *"was not built into this server"*) echo "web client missing from the binary" >&2; exit 1 ;;
        esac
        echo "smoke test passed"
        exit 0
    fi
    kill -0 "$pid" 2>/dev/null || break
    sleep 1
done

echo "server did not answer; its log:" >&2
cat "$log" >&2
exit 1
