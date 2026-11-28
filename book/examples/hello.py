"""Ask the server who it is. Needs no session and changes nothing."""

from lanline import Lanline, run


def main():
    server = Lanline()
    info = server.get("/server")
    print("Server version:", info["version"])
    print("Computer name: ", info["hostname"])
    device = info["selected_device"]
    print("Radio:         ", device["label"] if device else "none")
    print("Can do:        ", ", ".join(info["capabilities"]))


run(main)
