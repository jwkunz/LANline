"""Find LANline servers on your network by listening for their announcements."""

import json
import socket
import time

PORT = 50055
LISTEN_SECONDS = 4


def main():
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    sock.bind(("0.0.0.0", PORT))
    sock.settimeout(0.5)
    servers = {}
    end = time.time() + LISTEN_SECONDS
    while time.time() < end:
        try:
            packet, _ = sock.recvfrom(65535)
            message = json.loads(packet)
        except (socket.timeout, ValueError):
            continue
        if message.get("magic") == "LANLINE-BEACON":
            servers[message["server_id"]] = message
    if not servers:
        print("No servers heard.")
    for s in servers.values():
        radio = s["device"]["label"] if s["device"] else "no radio"
        print(f"{s['c2_base_url']:32} {s['hostname']}  ({radio})")


main()
