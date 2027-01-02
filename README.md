# Luna Pet

<img src="https://raw.githubusercontent.com/jagdishsah126/Luna_Pet/laptop/icon.png" width="110" alt="Luna, a white Himalayan fox with pink sakura petals">

Luna is an offline animated fox who keeps you company while you study. She can walk across your screen, remind you to drink water, time a study session and get sleepy at 10:30 PM Nepal time.

| Device | Source and instructions | Installer |
| --- | --- | --- |
| Linux Mint XFCE · X11 · x86-64 | [laptop · Rust and GTK 3](https://github.com/jagdishsah126/Luna_Pet/tree/laptop) | [Luna Fox 1.4.2 (.deb)](https://github.com/jagdishsah126/Luna_Pet/releases/download/laptop-v1.4.2/luna-fox_1.4.2_amd64.deb) |
| Android 8+ · includes Android 13 | [mobile · Kotlin](https://github.com/jagdishsah126/Luna_Pet/tree/mobile) | [Luna Play 1.2.0 (.apk)](https://github.com/jagdishsah126/Luna_Pet/releases/download/mobile-v1.2.0/Luna-Fox-Android-1.2.0.apk) |

Each platform branch includes the original sprites, build scripts, and tests. The latest Linux installer is built, tested, and published from the same artifact in [GitHub Releases](https://github.com/jagdishsah126/Luna_Pet/releases/tag/laptop-v1.4.2), with a SHA-256 checksum. Android releases include a signed APK and checksums. Earlier installers remain in their branch downloads folders. Choose a branch before cloning source.

## First launch

**Laptop** — Open Luna Fox from the applications menu. Luna explores the screen, follows your mouse and can look for flowers and hearts. Right-click for tricks, study mode, social reminders and preferences. A 60-minute YouTube lecture pass is available under Reminders; other recognized social feeds still count. From 22:30 through 05:59 Nepal time automatic movement pauses; it resumes at 06:00 without changing preferences.

**Mobile** — Open Garden to play without special permissions. For a floating companion, choose Explore, Perch or Stay on Home and tap Start floating Luna. Allow display over other apps and tap Start again. App timing and Instagram gestures are optional. Read the [mobile setup guide](https://github.com/jagdishsah126/Luna_Pet/tree/mobile#readme) before enabling them.

The Linux build was tested in a virtual XFCE session. The Android build passed package and timing checks. Physical phone testing is pending.

## License

The source code and associated documentation are licensed under the [MIT License](LICENSE). Jagdish Sah reserves all rights to [Luna’s artwork](ARTWORK.md), including the sprites and icons bundled with the apps.
