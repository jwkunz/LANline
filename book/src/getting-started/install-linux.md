# Install on Linux

These steps are written for **Ubuntu 22.04 or newer** and **Debian 12 or
newer**. Other distributions need glibc 2.35 or newer and SoapySDR 0.8; package
names differ.

Commands are typed into a terminal. `sudo` runs a command as administrator and
asks for your password.

## Part 1: try the demo (no radio needed)

1. Download `lanline-vX.Y.Z-linux-x86_64-demo.tar.gz` from the
   [Releases page](https://github.com/jwkunz/LANline/releases).
2. Unpack and run it:

   ```sh
   cd ~/Downloads
   tar xzf lanline-v*-linux-x86_64-demo.tar.gz
   cd lanline
   ./lanline-server --debug-tone
   ```

3. Look at the messages. A line like this tells you the address:

   ```text
   web client: open http://192.168.1.42:8730/  or  http://lanline.local:8730/
   ```

4. Open that address in a browser. You should see the LANline page connect. Press
   **Play** if the browser asks, and you will hear a steady 440 Hz tone. That
   proves the server, your network and audio all work.
5. Stop the server with **Ctrl+C**.

## Part 2: install the radio software

Install SoapySDR, its tools, and the plugin for your radio:

```sh
sudo apt update

# HackRF
sudo apt install soapysdr-tools soapysdr-module-hackrf hackrf

# RTL-SDR
sudo apt install soapysdr-tools soapysdr-module-rtlsdr rtl-sdr
```

**ADALM-Pluto:** Ubuntu 22.04 and Debian 12 do not package its plugin. Newer
releases do (`soapysdr-module-plutosdr`); check with
`apt search soapysdr-module`. Otherwise use
[radioconda](https://github.com/ryanvolz/radioconda) and
[build LANline from source](https://github.com/jwkunz/LANline#building-locally).

## Part 3: permission to use the USB device

The radio packages install rules that let members of the `plugdev` group use the
device:

```sh
sudo usermod -aG plugdev "$USER"
```

**Log out and back in** (or restart), then unplug and reconnect the radio.

## Part 4: check that SoapySDR sees your radio

```sh
SoapySDRUtil --find
```

You should see your device listed with its `driver` and serial number. If you do
not, fix this before going on; see [Troubleshooting](../projects/troubleshooting.md).

## Part 5: run the radio build

1. Download `lanline-vX.Y.Z-linux-x86_64-radio.tar.gz`.
2. Unpack it somewhere separate from the demo and run it:

   ```sh
   mkdir -p ~/lanline-radio && cd ~/lanline-radio
   tar xzf ~/Downloads/lanline-v*-linux-x86_64-radio.tar.gz
   cd lanline
   ./lanline-server --tls
   ```

`--tls` serves a secure (`https://`) page, which browsers require for the
microphone and the location button. Your browser warns about the certificate the
first time; see [Your first signal](first-signal.md).

Keep the files in the `lanline` folder together: the server needs the
`libopus.so.0` beside it.

### Pick a particular radio

```sh
./lanline-server --tls --device driver=hackrf
```

### Open the firewall (if you use one)

If other devices cannot connect and `ufw` is active:

```sh
sudo ufw allow 8730/tcp     # web page and API
sudo ufw allow 5353/udp     # the .local name
sudo ufw allow from 192.168.1.0/24 proto udp    # audio; use your network's range
```

Next: [Your first signal](first-signal.md).
