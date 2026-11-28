# Install the Android app

The app is a **client**: it listens to and controls a LANline server on your
network. It does not drive a radio by itself, so install a server first.

Any browser works too, so the app is optional. Its advantage is that it **finds
servers automatically**.

Needs Android 8.0 or newer.

## Install

1. On the phone, open the
   [Releases page](https://github.com/jwkunz/LANline/releases) and download
   `lanline-vX.Y.Z-android-debug.apk`.
2. Open the downloaded file.
3. Android asks to allow installing apps from this source. Allow it for your
   browser or file manager, then choose **Install**. You can turn the permission
   off afterwards.

This is a *debug* build installed outside the Play Store ("sideloading"). If you
later install a newer one and Android refuses because the signature differs,
uninstall the old app first.

## Connect

1. Put the phone on the same Wi-Fi network as the server.
2. Open LANline. It listens for the server's announcement and connects.
3. If a [multi-radio fleet](running.md#several-radios-at-once) is present, the
   app shows a **Select radio** list.

If nothing appears, type the server's address (for example
`192.168.1.42:8730`) and press **Connect**. Guest Wi-Fi networks and some
routers block devices from seeing each other.

The app asks for the **microphone** only for push-to-talk, and the **camera**
only for sending slow-scan TV pictures.
