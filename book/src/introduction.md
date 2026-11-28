# Welcome

**LANline** turns a software-defined radio into a network appliance. Plug the
radio into one computer, run the LANline server there, and listen from any web
browser or Android phone on your home network.

![Antenna to SDR to LANline server to your devices](images/system.svg)

With it you can:

- listen to weather radio, FM and AM broadcasts, walkie-talkies and amateur
  repeaters;
- watch aircraft, ships and APRS stations appear on a radar-style display;
- receive slow-scan television pictures;
- see the radio spectrum as a live waterfall;
- if you are licensed and choose to enable it, transmit;
- and control all of it from your own programs.

## How to read this book

| If you want to... | Go to |
|---|---|
| get it running | [Getting Started](getting-started/what-you-need.md) |
| write programs that use it | [API Guide](api/basics.md) |
| find something to build | [Projects to try](projects/projects.md) |
| fix a problem | [Troubleshooting](projects/troubleshooting.md) |
| understand radio, networks and the signals | [Appendix: Radio Primer](primer/waves.md) |

No engineering background is assumed. Where a chapter relies on an idea from
radio or networking, it links to the primer. The programming examples use
Python and are short enough to type in and change.

## Before you start

You do **not** need a radio to begin. LANline has a *demo* build with a test
tone, so you can install it, open the web page and try the programming examples
with only a computer.

Receiving the signals described here is generally lawful in the United States.
**Transmitting is regulated**, is switched off unless you turn it on, and
usually needs a licence. Read [Transmitting legally](getting-started/transmitting.md)
first. Rules differ in other countries. Nothing here is legal advice.
