# Your first signal

You have a [radio build](what-you-need.md) running and `SoapySDRUtil --find`
shows your radio. (Using the demo? Pick **Debug Tone** and skip the antenna.)

## 1. Open the page

Use the address the server printed, such as `https://lanline.local:8730/`.

With `--tls`, the browser warns **"Your connection is not private"**. Your server
made its own certificate, which no public authority vouches for. Check that the
address is your server's, choose **Advanced**, then **Proceed**. You do this once
per browser.

The **Connection** card turns green when connected.

## 2. Set your location

Press **📍 My location** and allow it. LANline uses this to sort station lists by
distance and to centre the radar display.

## 3. Tune weather radio

In the **Mode** strip choose **NOAA Weather**. This is the easiest first signal:
it transmits continuously and is strong across most of the U.S. Outside the U.S.,
choose **FM Broadcast**.

Pick the nearest transmitter in the list, then press **Start receiver** in the
**Now playing** card. If you hear nothing, the browser may need a click on the
audio **Play** button.

## 4. Improve the signal

Open **⚙ Radio options** and adjust the gain:

| HackRF control | What it is | Starting point |
|---|---|---:|
| AMP | front amplifier, on or off | 0 (off) |
| LNA | first stage gain | 32 |
| VGA | second stage gain | 30 |

Raise gain until the audio stops improving. Too much causes distortion. Then try
moving the antenna: near a window, higher up, standing vertically.

The **Telemetry** card shows:

- **RSSI**: signal strength in dBFS (closer to 0 is stronger).
- **SNR**: how far above the noise. Higher is better.
- **Squelch**: whether audio is being passed.
- **Overruns**: lost samples. A rising number means the computer is struggling.

## 5. Look around

- **Seek** steps through channels until it finds a signal.
- **Analysis** mode shows a waterfall, so you can see what is on the air.
- The **record** button saves what you hear as a `.wav` file on the server.

## If it did not work

See [Troubleshooting](../projects/troubleshooting.md).
