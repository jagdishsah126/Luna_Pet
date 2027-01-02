# Luna Play Android 2.0 beta · mobile branch

[Stable Android 1.2.4 APK](https://github.com/jagdishsah126/Luna_Pet/raw/refs/heads/mobile/downloads/Luna-Fox-Android-1.2.4.apk) · [Stable APK checksums](downloads/SHA256SUMS) · [All platforms](https://github.com/jagdishsah126/Luna_Pet)

## Stable Android 1.2.4

### Installing the signed APK (Android 8+ / Play Protect)

1. Download `Luna-Fox-Android-1.2.4.apk` only from this repository's official stable release or archive. Verify the SHA-256 before opening it:
   ```sh
   sha256sum Luna-Fox-Android-1.2.4.apk
   # Expected: 2a11bd614bad9ccf96c184147514567c28712a731e2359e4511f800919fb211b
   ```
2. Open the APK from Downloads. If prompted to allow installation from this source, enable **Allow from this source** only for the browser/file manager being used, then return to the installer.
3. Keep Google Play Protect enabled. If asked, allow its scan to finish; if it flags the APK as harmful or blocks installation, stop rather than disabling protection. A sideload warning is not a safety guarantee.
4. Install as an update to Luna Play if offered. Do not uninstall an existing stable app to overcome a signature mismatch. Revoke the temporary install-from-this-source permission after installation.
5. Open Luna Play. Garden works without extra permissions; for the overlay, go to Home → Start floating Luna, grant display-over-other-apps permission, return and tap Start again.

Menu labels may vary by Android version and manufacturer.

## New in 2.0 beta (Android 8+)

Luna remains the default. Open **Friends** to switch between six built-in companions: Luna (fox), Pipal (red panda), Tara (moon rabbit), Kalo (cat), Alya (original silver-haired chibi interpretation with occasional Russian phrases), and Mahiru Shiina (original golden-haired chibi interpretation with gentle replies). The latter two are unofficial fan interpretations of the requested fictional characters, not assets from their shows or recordings of their actors. New art is rendered with Android Canvas, animating the existing pose IDs; no sprite downloads or heavy graphics framework.

- The chosen companion appears in the floating overlay, Home, Garden, reminder cards and the expanded notification. Each keeps separate local mood meters, friendship, pats, snacks, finds, completed study sessions and chat counts. Study hours are learned from completed focus sessions; switching during focus preserves the original study companion.
- Edit your owner name and optional birthday. Blank names become “friend.” Optional soft click reaction tones are off by default and pause during focus, low power, and Nepal bedtime. Existing movement, reminders, notification date, Usage Access and optional Reel gesture controls are retained. Android has no X11 window geometry, so Linux window-perching is represented by the existing safe edge mode, not screen capture.
- Import up to 12 named PNG/JPEG portrait guests (8 MB, 4096 pixels per side maximum). Each receives its own local portrait, counters and memory. Portraits are scaled locally and bob/flip as a unit, not a full sprite animation. Removed portraits no longer appear; their historical counters remain local. No outside art is copied into the source.
- **Friends → Chat** starts with offline keyword replies. Optional OpenAI, Gemini-compatible, Anthropic and custom HTTPS Chat Completions connections support a user-supplied model ID and key. Other protocols need a compatible gateway. Local HTTP/Ollama endpoints are not enabled on mobile. Select a trusted endpoint first; every remote Send confirms the host. The app sends the typed message, character description and mood, plus up to three previous exchanges, but no device activity, birthday, name, screen contents or app history. API keys never enter preferences or the repository, and are cleared when switching providers/endpoints or leaving the foreground chat. Changing a key or model clears prior exchanges. Remote requests use bounded output, response size, connect/read and wall-clock timeouts, cancellation and offline fallback. Fees and provider retention may apply. Optional read-aloud uses an available installed offline English device voice; it does not imitate an actor's voice.
- Android 2.0 adds INTERNET permission for the explicit optional chat path only. HTTPS is required, redirects rejected, and cleartext disabled. The overlay and local reminders never contact a model, and no tracking or background chat is added.

### Quiet companion guardrails

- Keep the 22:30 Nepal bedtime, quiet hours and no lock-screen alerts. Preserve existing unlocked-screen reminder cadence; no new nagging, guilt, streak pressure, chat notifications, or automatic conversation prompts.
- Chat is optional, user-initiated and brief. It must never postpone water, the 25-minute focus timer, bedtime, or a screen break. Encouraging someone to put the phone down is a successful outcome.
- No chat or friendship feature may punish absence, demand attention, or turn rest into a failed task. Preserve the ability to leave, mute, and stop the overlay.

### Safe installation during beta

The source on the existing `mobile` branch has version 2.0.0, but the official 1.2.4 download remains untouched. An in-place upgrade needs the original release signing key. Do **not** uninstall the stable app to get around a signature mismatch. The CI preview uses a separate application ID, `np.com.jagdishsah.luna.play.preview`, with an explicitly disposable signing key, and is available in the latest successful Actions run's artifact. This preview can be installed alongside the stable app, with separate preferences; only run one floating overlay at a time. Preview keys are not a stable upgrade path and may vary per build. The original signed 2.0 upgrade must be built by the owner using the original signing key. Physical Android testing is still pending.

## Previous Android 1.2 features (retained)

## Luna Play 1.2.0 · Android 8 and later

Install over Luna Play 1.1.0 without uninstalling. The original Luna Fox 1.0 is a different app.

- **Explore** visits randomized destinations in two dimensions. **Perch** keeps a smaller fox along an edge. **Stay** leaves Luna where you drag her.
- **Garden** works without any special permission. Choose a heart, flower, ruby or blue light. Tap or drag on the garden and lift your finger to see Luna react.
- **Settings** includes a smaller size, faster adventures and a snack button. Try feeding her a momo.
- **Care** groups focus, study and reminder controls. Focus and low battery trigger edge mode.

In the 1.2 release no new permissions were added; 2.0 adds Internet for explicit optional chat. On-device testing is pending. The app does not inspect the contents of other apps to find flowers or hearts.

## Vivo T2x 5G · Android 13

Android 13 is within the supported API range. This phone has not been tested directly.

1. Stop the original Luna Fox if installed. Luna Play installs separately and has its own settings.
2. Install the APK and launch Luna Play. Tap **Start floating Luna** and grant display over other apps. Return and tap Start again.
3. For the 30-minute social reminder, turn on **Track social and movie time** and grant **Usage Access**. Use **Preview angry Luna** to check the animation and offline speech.
4. If Luna disappears after the screen locks, check the app's background battery settings and allow background operation if desired. Menu labels vary by Funtouch OS version.
5. Reel gestures are optional. Leave them off if Android restricts the service. The other features work independently.


Personal offline Kotlin build for Android 8.0 or newer. For the owner-signed stable APK, follow the installation steps above. Do not bypass device administrator or malware warnings.

Open Luna Play → Home → Start floating Luna. Allow display over other apps for Luna Play, return and tap Start again. Notification access is not needed. Allow notifications to see the BS date and greeting. Expand the notification for a Himalayan scene that changes at 05:00, 12:00, 17:00 and 20:00 Nepal time. Toggle the date in Settings. Tap the notification and choose Home → Stop floating Luna. Settings → Keep notification when Luna rests keeps the card available without the overlay and restores it after a swipe on devices that allow dismissal. Expand the card and use Compact or Show scene to save the layout. Android controls actual expansion and may delay scheduled updates while idle. Drag to move, tap to wave, double-tap to jump, hold for settings. Walking, boot start and automatic tracking are optional. Stop also clears boot start. Android or phone power settings may stop the service or hide overlays, particularly on sensitive screens.

The pet sleeps after 90 seconds without touching her and gets sleepy after 22:30 in Nepal. She reacts to charging and low battery. Water and study intervals count unlocked screen time while Luna runs. At 30 minutes water appears for 8 seconds, and at 60 minutes a combined water and study card appears for 10 seconds. The cards have no skip button, but do not lock the phone. The 24 quotes rotate across 240 combinations with practice prompts. Sleep reminders run from 22:30 to 05:50 Nepal time at ten-minute intervals, while unlocked. Focus is a separate 25-minute timer. No lock-screen alerts.

Manual movie mode counts all active time until switched off. For automatic estimates, enable Track social and movie time and grant Usage Access in Android settings. Luna samples the foreground app about every five seconds. The full package list is in src/Rules.kt. Brave, YouTube and selected players count even when browsing or paused. Unsupported apps and background playback can be missed. A 30-second card appears per two hours, with the viewing day resetting at 06:00 Nepal time. Instagram, Facebook, YouTube, TikTok, X and Reddit share one continuous 30-minute limit. Disable automatic tracking and revoke Usage Access if you do not want this feature. The local tracking path does not contact the internet or save app names, page addresses or history. (1.x had no Internet permission.) It saves local settings, counters, position and timer progress.

## Changes in 1.1

Version 1.1 introduced a separate app ID and signature from 1.0. Settings from 1.0 do not transfer. The historical 1.1 build had no Internet permission. The timer uses Android usage events, not screen contents. Time includes paused video or messaging within a supported app. Switching among supported apps keeps the streak. Leaving the group, locking, or restarting the service resets it. Device-specific delays and multitasking may affect detection.

1. Enable Track social and movie time and grant Usage Access. Preview angry Luna to test voice and display. The 15-second alert shakes a large fox on a red card. Spoken scolding uses an installed offline English text-to-speech voice at the current media volume. It does not change volume or bypass silence settings. Without a compatible voice you still get a visual reminder.
2. Surprise tricks cycle through spinning, dancing, munching a generated word, leaping, looking around and swaying. Wake Luna with a tap. Automatic tricks pause during focus, reminders, nighttime, low battery and naps. The trick button previews the next action.
3. Optional Reel helper requires tracking, Allow Reel sessions, and Android Accessibility → Luna Reel gestures. Accessibility grants the ability to perform gestures. This app listens for window changes and does not request screen content. If your phone restricts this feature, leave it off. On an Instagram Reel in portrait, hold Luna until the session message appears. Up to three upward swipes follow at 20-second intervals. Tap Luna to cancel. Stop before navigating elsewhere within Instagram because Luna cannot distinguish Reels from messages or feeds. Sessions also stop when another app takes over, the device locks or an alert appears. Turn off the accessibility service when you no longer want gestures.

## Rebuild

Use Linux, Java 21, zip and Android SDK platform 35. Set SDK to a directory with android-35/android.jar and android-15/ containing Android Build Tools 35.0.0 (or symlink those directories). In $SDK/kt place Kotlin compiler-embeddable, stdlib and script-runtime 1.9.24, kotlin-reflect 1.6.10, JetBrains annotations 13.0 and trove4j 1.0.20200330 as JARs. Name the stdlib file kotlin-stdlib.jar. Run bash test.sh. Set KEYSTORE to your own keytool-generated keystore and KSPASS to its password in your environment. Run bash build.sh only with the original signing key for an in-place update. For a disposable test key, run PREVIEW=1 bash build.sh to produce a separate-ID preview APK instead. The APK goes one directory above this folder. No signing key is distributed.

The JVM checks cover scheduling, paths, profile validation, mood bounds, guest-independent rules and HTTPS input validation. CI compiles the Android source, verifies the preview APK signature, alignment, package ID and executable, and checks the previous stable APKs against their checksums. Real-phone UI, voice, provider calls, app permissions, overlays, swipes, reboot and battery usage still require device testing.

## License

The source code and associated documentation are licensed under the [MIT License](LICENSE). Jagdish Sah reserves all rights to [Luna’s artwork](ARTWORK.md), including the sprites and icons bundled with the apps.
