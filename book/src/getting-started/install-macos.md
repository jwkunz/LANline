# Install on macOS

For Macs with **Apple Silicon** (M1 or newer).

> The macOS builds are compiled and started automatically for every change, but
> have had little testing with real radios.

## Part 1: try the demo (no radio needed)

1. Download `lanline-vX.Y.Z-macos-arm64-demo.tar.gz` from the
   [Releases page](https://github.com/jwkunz/LANline/releases).
2. In **Terminal**:

   ```sh
   cd ~/Downloads
   tar xzf lanline-v*-macos-arm64-demo.tar.gz
   xattr -dr com.apple.quarantine lanline    # the app is unsigned
   cd lanline
   ./lanline-server --debug-tone
   ```

3. Open the address it prints, or `http://localhost:8730/`. You should hear a
   440 Hz tone. Allow incoming connections if macOS asks. Stop with **Ctrl+C**.

## Part 2: install the radio software

Install [Homebrew](https://brew.sh) if you do not have it, then:

```sh
brew update
brew install soapysdr
brew install soapyhackrf hackrf        # HackRF
brew install soapyrtlsdr librtlsdr     # RTL-SDR
SoapySDRUtil --find
```

The last command should list your radio.

The download is built against the SoapySDR version Homebrew offered at release
time. If the server reports that `libSoapySDR` is missing after a Homebrew
upgrade, check for a newer LANline release.

## Part 3: run the radio build

```sh
mkdir -p ~/lanline-radio && cd ~/lanline-radio
tar xzf ~/Downloads/lanline-v*-macos-arm64-radio.tar.gz
xattr -dr com.apple.quarantine lanline
cd lanline
./lanline-server --tls
```

Next: [Your first signal](first-signal.md).
