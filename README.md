# Luna Pet

<img src="https://raw.githubusercontent.com/jagdishsah126/Luna_Pet/laptop/icon.png" width="110" alt="Luna, a white Himalayan fox with pink sakura petals">

**A little companion for your screen, your studies and your everyday life.**

Luna began as an offline animated Himalayan fox. Today the project has independent Linux and Android editions, with local reminders, playful animations and quiet study sessions. Android 2.0 beta expands the world to six companions and optional conversations.

## Download & choose your edition

| Edition | Version | Download | Source & setup |
| --- | --- | --- | --- |
| Linux Mint XFCE · X11 · x86-64 | **1.4.2 stable** | [Debian package](https://github.com/jagdishsah126/Luna_Pet/releases/download/laptop-v1.4.2/luna-fox_1.4.2_amd64.deb) · [SHA-256](https://github.com/jagdishsah126/Luna_Pet/releases/download/laptop-v1.4.2/SHA256SUMS) | [laptop branch](https://github.com/jagdishsah126/Luna_Pet/tree/laptop) |
| Android 8+ | **1.2.4 stable** | [Signed APK](https://github.com/jagdishsah126/Luna_Pet/raw/refs/heads/mobile/downloads/Luna-Fox-Android-1.2.4.apk) · [SHA-256](https://github.com/jagdishsah126/Luna_Pet/blob/mobile/downloads/SHA256SUMS) | [mobile branch](https://github.com/jagdishsah126/Luna_Pet/tree/mobile) |
| Android 8+ | **2.0 beta** | [Preview build workflow](https://github.com/jagdishsah126/Luna_Pet/actions/workflows/mobile.yml) | [Beta guide](https://github.com/jagdishsah126/Luna_Pet/tree/mobile#new-in-20-beta-android-8) |

The Android 1.2.4 APK is archived on the mobile branch, not published as a separate GitHub Release. The older [1.2.0 release](https://github.com/jagdishsah126/Luna_Pet/releases/tag/mobile-v1.2.0) remains available. See [all releases](https://github.com/jagdishsah126/Luna_Pet/releases).

> **Beta installation:** Open a successful mobile workflow run and download its preview artifact. Extract the APK from the artifact archive. The preview has a separate application ID and a disposable signing key; it is not an in-place upgrade to stable. Preview builds may require reinstalling the preview app, losing its local data. Never uninstall the stable app to work around a signature mismatch. Run only one floating overlay at a time.

## What can Luna do?

| Feature | Linux 1.4.2 | Android 1.2.4 | Android 2.0 beta |
| --- | --- | --- | --- |
| Animated floating companion | Yes | Yes | Yes |
| Explore and stay modes | Yes | Yes | Yes |
| Water, study, bedtime and viewing reminders | Yes | Yes | Yes |
| 25-minute focus sessions | Yes | Yes | Yes |
| Mouse pursuit and optional visual exploration | Yes | — | — |
| Touchscreen garden and edge perch | — | Yes | Yes |
| Nepal BS notification date and sky scene | — | Yes | Yes |
| Six companions and imported portraits | — | — | Yes |
| Individual friendship and mood memories | — | — | Yes |
| Offline chat and optional model connections | — | — | Yes |

## Meet the Android 2.0 companions

| Companion | Personality |
| --- | --- |
| Luna | Curious Himalayan fox |
| Pipal | Playful red panda |
| Tara | Patient moon rabbit |
| Kalo | Dry-witted midnight cat |
| Alya | Silver-haired anime-inspired companion |
| Mahiru | Gentle golden-haired anime-inspired companion |

Choose a companion under **Friends**, play in the garden, give snacks and build individual friendship memories. Import up to 12 local PNG/JPEG portrait guests. Alya and Mahiru are unofficial fan interpretations, not official show artwork or voices.

Chat works offline by default. Optional OpenAI, Gemini-compatible, Anthropic and custom HTTPS connections require your own model and key, plus explicit confirmation before sending. Provider fees and retention policies may apply. See the [mobile privacy and setup details](https://github.com/jagdishsah126/Luna_Pet/tree/mobile#readme).

## First launch

**Linux:** Install the Debian package and launch Luna Fox from the applications menu. Right-click for movement, tricks, study mode and preferences. The optional YouTube lecture pass temporarily excludes recognized YouTube titles from the social timer. Automatic exploration rests from 22:30 to 05:59 Nepal time.

**Android:** Install the stable APK or separate beta preview. Garden works without special permissions. To float over other apps, open Home, tap Start, grant overlay permission, then return and tap Start again. Usage Access, notifications and Instagram gesture assistance are optional. On Android 2.0, Friends and offline chat can be used independently of the floating overlay.

## Privacy and permissions

Linux and Android reminders use local rules. Optional Linux screen sampling and foreground-app timing are performed locally; Android does not capture other apps' screen contents. Android 2.0 adds Internet permission for explicitly requested remote chat only. Keys are session-only; the app does not send saved profile fields or device activity as chat context. Read the platform guides before enabling optional permissions.

## Development and release status

- [Laptop source and build instructions](https://github.com/jagdishsah126/Luna_Pet/tree/laptop): Rust / GTK 3; Linux package tested in a virtual XFCE session.
- [Mobile source and build instructions](https://github.com/jagdishsah126/Luna_Pet/tree/mobile): Kotlin / native Android; automated rule tests and preview APK build checks.
- [Android 2.0 refinement commit](https://github.com/jagdishsah126/Luna_Pet/commit/e46210aaca5314f4d33cdc82d6299d31f9042755) and [its CI run](https://github.com/jagdishsah126/Luna_Pet/actions/runs/53280186114).
- Physical Android device testing, provider integration testing and owner-signed 2.0 release verification remain outstanding.

The default branch is a project overview. Choose the appropriate platform branch to build or contribute. Report bugs with the edition, version, device or OS, reproduction steps and expected behavior. Never include API keys in reports.

## License

Source code and associated documentation are licensed under the [MIT License](LICENSE). Jagdish Sah reserves all rights to [Luna’s artwork](ARTWORK.md), including sprites and icons bundled with the applications.
