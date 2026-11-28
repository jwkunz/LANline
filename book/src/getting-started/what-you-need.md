# What you need

## The pieces

| Piece | Notes |
|---|---|
| A computer for the server | Windows 10/11 (64-bit), Linux (64-bit x86), or an Apple Silicon Mac |
| A software-defined radio | optional at first; see below |
| An antenna | see [Antennas and range](../primer/antennas.md) |
| A network | the server and your listening devices on the same Wi-Fi or cabled network |
| Something to listen on | any modern web browser, or the Android app |

## Which radio?

| Radio | Good for | LANline status |
|---|---|---|
| **HackRF One** | receiving most things; transmitting | tested for receive and transmit on Linux |
| **ADALM-Pluto** | receiving from 70 MHz up | tested for receive on Linux |
| **RTL-SDR** | an inexpensive receive-only start | expected to work, not yet verified |
| Others with a SoapySDR plugin | | untested |

Windows and macOS builds are compiled and started automatically for every
change, but have had **far less testing with real radios** than Linux.

## Two kinds of server download

Every system has two downloads on the
[Releases page](https://github.com/jwkunz/LANline/releases):

| Download name ends in | Uses a real radio? | Install first | Use it to |
|---|:---:|---|---|
| `-demo` | **No** | nothing | try the interface, check your network, learn the API |
| `-radio` | Yes | SoapySDR and your radio's plugin | actually receive and transmit |

If you plugged in a radio and LANline cannot see it, check that you did not
download the demo.

The `-radio` download also contains **`lanline-hypervisor`**, which runs several
radios at once.

## Choose your guide

- [Linux](install-linux.md)
- [Windows](install-windows.md)
- [macOS](install-macos.md)
- Then, if you like, the [Android app](install-android.md)

File names include the version, written here as `vX.Y.Z`. Use the newest.
