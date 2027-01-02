# Luna Pet

<img src="https://raw.githubusercontent.com/jagdishsah126/Pet/laptop/icon.png" width="110" alt="Luna, a white Himalayan fox with pink sakura petals">

**Luna — an offline companion fox for Linux and Android. Reminders, study focus, a small garden.**

![Linux 2.0 beta companion preview: Luna, Pipal, Tara and Kalo](https://raw.githubusercontent.com/jagdishsah126/Pet/linux-v2/preview/companions.png)

*Linux 2.0 beta companion preview.*

Luna began as an offline animated Himalayan fox. Today the project has independent Linux and Android editions, with local reminders, playful animations and quiet study sessions. Linux and Android 2.0 betas expand the world with multiple companions, individual journals and optional conversations.

## Download & choose your edition

| Edition | Version | Download | Source & setup |
| --- | --- | --- | --- |
| Linux Mint XFCE · X11 · x86-64 | **1.4.2 stable** | [Debian package](https://github.com/jagdishsah126/Pet/releases/download/laptop-v1.4.2/luna-fox_1.4.2_amd64.deb) · [SHA-256](https://github.com/jagdishsah126/Pet/releases/download/laptop-v1.4.2/SHA256SUMS) | [laptop branch](https://github.com/jagdishsah126/Pet/tree/laptop) |
| Linux Mint XFCE · X11 · x86-64 | **2.0 beta 3** | [Tested Debian package](https://github.com/jagdishsah126/Pet/raw/refs/heads/linux-v2/preview/luna-fox_2.0.0~beta3_amd64.deb) · [SHA-256](https://github.com/jagdishsah126/Pet/blob/linux-v2/preview/SHA256SUMS) | [linux-v2 branch](https://github.com/jagdishsah126/Pet/tree/linux-v2) |
| Android 8+ | **1.2.4 stable** | [Signed APK](https://github.com/jagdishsah126/Pet/raw/refs/heads/mobile/downloads/Luna-Fox-Android-1.2.4.apk) · [SHA-256](https://github.com/jagdishsah126/Pet/blob/mobile/downloads/SHA256SUMS) | [mobile branch](https://github.com/jagdishsah126/Pet/tree/mobile) |
| Android 8+ | **2.0 beta** | [Preview build workflow](https://github.com/jagdishsah126/Pet/actions/workflows/mobile.yml) | [Beta guide](https://github.com/jagdishsah126/Pet/tree/mobile#new-in-20-beta-android-8) |

For Android installation and checksum verification, see the [stable installation guide](https://github.com/jagdishsah126/Pet/tree/mobile#stable-android-124). Browse [all releases](https://github.com/jagdishsah126/Pet/releases) for other versions.

> **Linux beta:** The beta upgrades the existing `luna-fox` package in place and keeps local preferences. Quit Luna before upgrading; keep a trusted stable installer if you need to downgrade. The optional Alya and Mahiru slots require locally imported artwork, not included in the public package.

> **Android beta installation:** Open a successful mobile workflow run and download its preview artifact. Extract the APK from the artifact archive. The preview has a separate application ID and a disposable signing key; it is not an in-place upgrade to stable. Preview builds may require reinstalling the preview app, losing its local data. Never uninstall the stable app to work around a signature mismatch. Run only one floating overlay at a time.

## What can Luna do?

| Feature | Linux 1.4.2 | Linux 2.0 beta | Android 1.2.4 | Android 2.0 beta |
| --- | --- | --- | --- | --- |
| Animated floating companion | Yes | Yes | Yes | Yes |
| Explore and stay modes | Yes | Yes | Yes | Yes |
| Water, study, bedtime and viewing reminders | Yes | Yes | Yes | Yes |
| 25-minute focus sessions | Yes | Yes | Yes | Yes |
| Mouse pursuit and optional visual exploration | Yes | Yes | — | — |
| Size 60–200% and movement speed 50–200% | — | Yes | — | — |
| Touchscreen garden and edge perch | — | — | Yes | Yes |
| Nepal BS notification date and sky scene | — | — | Yes | Yes |
| Multiple companions and imported portraits | — | Four bundled, guest + two private slots | — | Six bundled + guests |
| Individual friendship and mood memories | — | Yes | — | Yes |
| Offline chat and optional model connections | — | Yes | — | Yes |

## A companion, not another reason to stay online

Luna rests at 22:30 Nepal time. Keep existing local water reminders, the 25-minute focus timer and real breaks ahead of conversation. No new nagging, guilt, attention demands, chat notifications or lock-screen noise. Chat is optional, brief and user-initiated; walking away is always a good outcome. These are release guardrails for every companion, including future 2.0 builds.

## Meet the 2.0 companions

| Companion | Personality |
| --- | --- |
| Luna | Curious Himalayan fox |
| Pipal | Playful red panda |
| Tara | Patient moon rabbit |
| Kalo | Dry-witted midnight cat |
| Alya | Silver-haired anime-inspired companion |
| Mahiru | Gentle golden-haired anime-inspired companion |

Linux V2 includes Luna, Pipal, Tara and Kalo, one generic guest, and two optional private slots for Alya and Mahiru. Import your own permitted portrait or 88-frame sprite sheet into each slot using the companion lounge. The two optional slots retain independent journals; artwork is stored locally, never shipped with the Linux package.

On Android, choose a companion under **Friends**, play in the garden, give snacks and build individual friendship memories. Import up to 12 local PNG/JPEG portrait guests. Alya and Mahiru are unofficial fan interpretations, not official show artwork or voices.

Chat works offline by default. Optional OpenAI, Gemini-compatible, Anthropic and custom HTTPS connections require your own model and key, plus explicit confirmation before sending. Provider fees and retention policies may apply. See the [mobile privacy and setup details](https://github.com/jagdishsah126/Pet/tree/mobile#readme).

## First launch

**Linux:** Install the Debian package and launch Luna Fox from the applications menu. Right-click for movement, tricks, study mode and preferences. The optional YouTube lecture pass temporarily excludes recognized YouTube titles from the social timer. Automatic exploration rests from 22:30 to 05:59 Nepal time. Linux V2 also offers the companion lounge, window interaction, mood and friendship journals and optional local or remote chat. Right-click to change size (60–200%) and movement speed (50–200%).

**Android:** Install the stable APK or separate beta preview. Garden works without special permissions. To float over other apps, open Home, tap Start, grant overlay permission, then return and tap Start again. Usage Access, notifications and Instagram gesture assistance are optional. On Android 2.0, Friends and offline chat can be used independently of the floating overlay.

## Privacy and permissions

Linux and Android reminders use local rules. Optional Linux screen sampling and foreground-app timing are performed locally; Android does not capture other apps' screen contents. Linux V2 and Android 2.0 can connect to a provider only for explicitly requested remote chat; otherwise both work offline. Keys are session-only; the app does not send saved profile fields or device activity as chat context. Read the platform guides before enabling optional permissions.

## Development and release status

- [Laptop source and build instructions](https://github.com/jagdishsah126/Pet/tree/laptop): Rust / GTK 3; Linux package tested in a virtual XFCE session.
- [Linux 2.0 beta source](https://github.com/jagdishsah126/Pet/tree/linux-v2): Rust / GTK 3 and an on-demand Python GTK lounge; [beta 3 size and speed update](https://github.com/jagdishsah126/Pet/commit/16cfbf7bbb114a05c2f678ea4144a9d25fe4cc2c) and [successful package CI](https://github.com/jagdishsah126/Pet/actions/runs/53283693179).
- [Mobile source and build instructions](https://github.com/jagdishsah126/Pet/tree/mobile): Kotlin / native Android; automated rule tests and preview APK build checks.
- [Android 2.0 refinement commit](https://github.com/jagdishsah126/Pet/commit/e46210aaca5314f4d33cdc82d6299d31f9042755) and [its CI run](https://github.com/jagdishsah126/Pet/actions/runs/53280186114).
- Physical Linux desktop and Android device testing, provider integration testing and owner-signed 2.0 release verification remain outstanding.

The default branch is a project overview. Choose the appropriate platform branch to build or contribute. Report bugs with the edition, version, device or OS, reproduction steps and expected behavior. Never include API keys in reports.

## License

Source code and associated documentation are licensed under the [MIT License](LICENSE). Jagdish Sah reserves all rights to [Luna’s artwork](ARTWORK.md), including sprites and icons bundled with the applications.
