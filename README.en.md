# WaveRelay Enhanced

[Español](README.md) · **English** · [Upstream project](https://github.com/MuRongPIG/WaveRelay)

Listen to Android audio on Windows over USB or Wi-Fi. Connect Bluetooth headphones to switch automatically, or press a number to keep WaveRelay on a specific output. Other applications keep their own audio settings.

## First run on Windows x64

1. Open **Releases**, download **WaveRelay-Enhanced-0.2.0-Windows-x64.zip**, and extract all files together. This package is unsigned.
2. Connect one Android 11 or newer phone. Enable USB debugging and authorize only your own computer. For Wi-Fi, pair the phone in `waverelay.exe`. The graphical interface requires WebView2.
3. On a new PC, open **Dependencies** in `waverelay.exe` to set up ADB and the scrcpy server. Alternatively, open PowerShell in the extracted folder and, if you accept the [Android SDK terms](https://developer.android.com/studio/terms), run `.\waverelay.exe setup all --accept-android-sdk-license`. Downloading the tools requires Internet access.
4. Turn down the Windows volume first. Close any other WaveRelay streams and run **WaveRelay Enhanced.cmd**. On Android 11, keep the screen unlocked during startup.

The Spanish console launcher uses a 100 ms buffer and enables the experimental Android volume helper. If Windows blocks the script, check the ZIP origin and checksum before unblocking it in Properties and extracting again. To skip the Android volume helper, run `.\waverelay.exe play --buffer-ms 100` and confirm commands with Enter.

## Choose an output

| Launcher key | Action |
| --- | --- |
| **1–9** | Pin the corresponding output. For ten or more outputs, enter the number and press Enter. |
| **0** | Return to the Windows default and resume automatic switching. |
| **L** | Refresh the list. The arrow marks the active output. |
| **Ctrl+C** | Stop the stream. |

Automatic mode checks for new outputs about once per second and skips newly connected profiles identified as hands-free. Disconnecting a pinned output restores automatic mode. Windows must expose the new connection as a distinct output. To try the selector silently, run `.\waverelay.exe salidas` and use Enter.

## Volume and compatibility

Control WaveRelay in the Windows volume mixer. The temporary `RelayVolume.dex` helper tries to keep the remote media output at full volume during streaming. **Muting the phone may leave PC audio playing.** Moving the phone slider can cause a brief dip. This feature was tested on a Xiaomi running Android 12 with 15 volume steps. It relies on internal Android interfaces and may fail on other devices. If it fails, streaming can continue at the phone's normal level.

## Build from source

Install stable Rust (MSVC), Visual Studio C++ Build Tools, Windows SDK, WebView2, JDK 17 or newer and [R8 8.3.37 with D8](https://storage.googleapis.com/r8-releases/raw/8.3.37/r8.jar). From the source root with the downloaded JAR in the current directory, run in PowerShell

```powershell
cargo test --release --locked
.\windows\Build.ps1 -R8Jar .\r8.jar
```

Find the package in `target\WaveRelay-Enhanced`. Each release tag contains the corresponding source. See [the upstream guide](UPSTREAM.md) for GUI and protocol details.

## Credits and licensing

Independent fork of [MuRongPIG's WaveRelay](https://github.com/MuRongPIG/WaveRelay), available under [GPL-3.0-only](LICENSE) without warranty. Version 0.2.0 changes on December 21, 2026 include output switching and recovery, Spanish console controls, a temporary volume helper, and a thread handle fix in CPAL 0.15.3. See [third-party notices](THIRD-PARTY-NOTICES.txt). ADB and scrcpy are downloaded separately.
