# Install on Windows

For **Windows 10 or 11, 64-bit**.

> The Windows builds are compiled and started automatically for every change,
> but have had much less testing with real radios than the Linux builds. Please
> [report what you find](https://github.com/jwkunz/LANline/issues).

## Part 1: try the demo (no radio needed)

1. Download `lanline-vX.Y.Z-windows-x86_64-demo.zip` from the
   [Releases page](https://github.com/jwkunz/LANline/releases).
2. Right-click the file, choose **Extract All...**, and open the extracted
   `lanline` folder.
3. Click in the folder's address bar, type `powershell`, and press Enter. A
   terminal opens in that folder.
4. Run:

   ```powershell
   .\lanline-server.exe --debug-tone
   ```

5. **SmartScreen** may warn that the app is unrecognised, because it is not
   signed: choose **More info**, then **Run anyway**.
6. **Windows Firewall** asks whether to allow it: tick **Private networks** and
   allow. Without this, other devices cannot connect.
7. Look for a line like this and open the address in a browser:

   ```text
   web client: open http://192.168.1.42:8730/  or  http://lanline.local:8730/
   ```

   On the same computer, `http://localhost:8730/` also works.
8. You should hear a steady 440 Hz tone (press **Play** if asked). Stop the
   server with **Ctrl+C**.

## Part 2: install PothosSDR

PothosSDR is a free bundle containing SoapySDR and plugins for common radios.

1. Download
   [`PothosSDR-2021.07.25-vc16-x64.exe`](https://downloads.myriadrf.org/builds/PothosSDR/PothosSDR-2021.07.25-vc16-x64.exe).
   It is the version LANline is built against.
2. Run the installer.
3. When asked, select **Add PothosSDR to the system PATH** (for all users or for
   yourself). **This step is essential**: it is how LANline finds `SoapySDR.dll`.
4. Finish, then close any open terminals so that they pick up the new PATH.

If the installer says your PATH is too long to change, add
`C:\Program Files\PothosSDR\bin` yourself: search the Start menu for
*Edit the system environment variables*, then **Environment Variables**, select
**Path**, **Edit**, **New**.

PothosSDR includes support for **HackRF** and **RTL-SDR**. Its documentation does
not list the **ADALM-Pluto**, so do not count on Pluto working with this setup.

## Part 3: install the USB driver with Zadig

Windows needs a generic USB driver (**WinUSB**) before SDR software can talk to
the radio.

1. Plug in the radio.
2. Start **Zadig** (PothosSDR adds a shortcut in the Start menu; it is also at
   [zadig.akeo.ie](https://zadig.akeo.ie/)).
3. Choose **Options → List All Devices**.
4. Select your radio, for example *HackRF One*. For an RTL-SDR select
   *Bulk-In, Interface (Interface 0)*.
5. Check that the target driver is **WinUSB**, then press **Install Driver** (or
   **Replace Driver**).

**Choose carefully.** Replacing the driver of the wrong device (a mouse, a
keyboard) will stop it working.

## Part 4: check that SoapySDR sees your radio

In a **new** PowerShell window:

```powershell
SoapySDRUtil --find
```

Your radio should be listed. If the command is "not recognized", the PATH step in
Part 2 did not take effect. If it runs but finds nothing, revisit Zadig.

## Part 5: run the radio build

1. Download `lanline-vX.Y.Z-windows-x86_64-radio.zip` and extract it to its own
   folder, such as `C:\LANline`.
2. Open PowerShell in the extracted `lanline` folder and run:

   ```powershell
   .\lanline-server.exe --tls
   ```

3. Allow it through the firewall on private networks.
4. Open the `https://` address it prints.

Keep the `.dll` files beside the `.exe`.

To select a particular radio:

```powershell
.\lanline-server.exe --tls --device driver=hackrf
```

### If the window closes immediately

Run it from PowerShell, as above, so that the message stays visible. A message
about a missing `SoapySDR.dll` means PothosSDR is not on the PATH.

Next: [Your first signal](first-signal.md).
