# Running it all the time

## Useful options

Run `lanline-server --help` for the full list.

| Option | Effect |
|---|---|
| `--tls` | serve `https://` |
| `--device driver=hackrf` | choose the radio |
| `--c2-port 9000` | change the web port from 8730 |
| `--mdns-name attic` | answer to `attic.local` |
| `--freq-correction-ppm -8.9` | correct your radio's frequency error |
| `--iq-dir DIR` | where recordings are saved |
| `--flight-lookup false` | never contact the internet |
| `--enable-tx` | allow transmitting |
| `--debug-tone` | test tone, no radio |

Every option can also be set with an environment variable, for example
`LANLINE_DEVICE=driver=hackrf` or `LANLINE_TLS=true`.

## Linux: a systemd service

The `-radio` download includes the service files. From inside the `lanline`
folder:

```sh
mkdir -p ~/.local/bin ~/.config/systemd/user ~/.config/lanline ~/.local/share/lanline
cp lanline-server libopus.so.0 ~/.local/bin/
cp lanline-server.service ~/.config/systemd/user/
cp run-server.env.sample ~/.config/lanline/server.env
nano ~/.config/lanline/server.env          # choose your settings
systemctl --user daemon-reload
systemctl --user enable --now lanline-server
loginctl enable-linger "$USER"             # keep running after you log out
journalctl --user -u lanline-server -f     # watch the messages
```

## Windows: Task Scheduler

1. Open **Task Scheduler** and choose **Create Task**.
2. **General**: name it *LANline*.
3. **Triggers**: *At log on*.
4. **Actions**: *Start a program*. Program:
   `C:\LANline\lanline\lanline-server.exe`. Arguments: `--tls`. *Start in*:
   `C:\LANline\lanline`.
5. **Settings**: untick *Stop the task if it runs longer than...*.

Run it once by hand first so that you can answer the firewall prompt.

## macOS: launchd

Edit the paths in the included `com.numerius.lanline.plist`, then:

```sh
cp com.numerius.lanline.plist ~/Library/LaunchAgents/
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/com.numerius.lanline.plist
```

## Several radios at once

`lanline-hypervisor`, in the `-radio` download, starts one server for each radio
and gives each its own ports. Copy the sample file and describe your radios:

```toml
[defaults]
tls = true
enable_tx = false

[[radio]]
label = "VHF"
device = "driver=hackrf"

[[radio]]
label = "Aircraft"
device = "driver=rtlsdr"
```

```sh
./lanline-hypervisor --config fleet.toml
```

On Windows, use `.\lanline-hypervisor.exe`. Radios are served on ports 8730,
8731 and so on, and `http://<server>:8720/` lists them all. A server that crashes
is restarted automatically. Full details are in the
[hypervisor reference](https://github.com/jwkunz/LANline/blob/main/docs/hypervisor.md).

## Secure pages without warnings

[`mkcert`](https://github.com/FiloSottile/mkcert) can make certificates your own
devices trust:

```sh
mkcert -install
mkcert lanline.local localhost 192.168.1.42
lanline-server --tls-cert lanline.local+2.pem --tls-key lanline.local+2-key.pem
```

Each device that should trust it needs mkcert's root certificate installed.
