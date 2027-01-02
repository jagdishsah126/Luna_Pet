# Luna Play Android 1.2.0

[Download Luna-Fox-Android-1.2.0.apk](https://github.com/jagdishsah126/Luna_Pet/raw/refs/heads/mobile/downloads/Luna-Fox-Android-1.2.0.apk) · [SHA-256](downloads/SHA256SUMS) · [All platforms](https://github.com/jagdishsah126/Luna_Pet)

## Luna Play 1.2.0 · Android 8 and later

Install over Luna Play 1.1.0 without uninstalling. The original Luna Fox 1.0 is a different app.

- **Explore** visits randomized destinations in two dimensions. **Perch** keeps a smaller fox along an edge. **Stay** leaves Luna where you drag her.
- **Garden** works without any special permission. Choose a heart, flower, ruby or blue light. Tap or drag on the garden and lift your finger to see Luna react.
- **Settings** includes a smaller size, faster adventures and a snack button. Try feeding her a momo.
- **Care** groups focus, study and reminder controls. Focus and low battery trigger edge mode.

No new permissions. On-device testing is pending. The app does not inspect the contents of other apps to find flowers or hearts.

## Vivo T2x 5G · Android 13

Android 13 is within the supported API range. This phone has not been tested directly.

1. Stop the original Luna Fox if installed. Luna Play installs separately and has its own settings.
2. Install the APK and launch Luna Play. Tap **Start floating Luna** and grant display over other apps. Return and tap Start again.
3. For the 30-minute social reminder, turn on **Track social and movie time** and grant **Usage Access**. Use **Preview angry Luna** to check the animation and offline speech.
4. If Luna disappears after the screen locks, check the app's background battery settings and allow background operation if desired. Menu labels vary by Funtouch OS version.
5. Reel gestures are optional. Leave them off if Android restricts the service. The other features work independently.


Personal offline Kotlin build for Android 8.0 or newer. The APK is self-signed. Open it on your phone and follow the installer. If Android requires approval for the installer app, allow only that app for this install and turn that permission back off afterward. Do not bypass device administrator or malware warnings.

Open Luna Play → Home → Start floating Luna. Allow display over other apps for Luna Play, return and tap Start again. Notification access is not needed. Allow notifications to see the BS date and greeting. Expand the notification for a Himalayan scene that changes at 05:00, 12:00, 17:00 and 20:00 Nepal time. Toggle the date in Settings. Tap the notification and choose Home → Stop floating Luna. Settings → Keep notification when Luna rests keeps the card available without the overlay and restores it after a swipe on devices that allow dismissal. Expand the card and use Compact or Show scene to save the layout. Android controls actual expansion and may delay scheduled updates while idle. Drag to move, tap to wave, double-tap to jump, hold for settings. Walking, boot start and automatic tracking are optional. Stop also clears boot start. Android or phone power settings may stop the service or hide overlays, particularly on sensitive screens.

The pet sleeps after 90 seconds without touching her and gets sleepy after 22:30 in Nepal. She reacts to charging and low battery. Water and study intervals count unlocked screen time while Luna runs. At 30 minutes water appears for 8 seconds, and at 60 minutes a combined water and study card appears for 10 seconds. The cards have no skip button, but do not lock the phone. The 24 quotes rotate across 240 combinations with practice prompts. Sleep reminders run from 22:30 to 05:50 Nepal time at ten-minute intervals, while unlocked. Focus is a separate 25-minute timer. No lock-screen alerts.

Manual movie mode counts all active time until switched off. For automatic estimates, enable Track social and movie time and grant Usage Access in Android settings. Luna samples the foreground app about every five seconds. The full package list is in src/Rules.kt. Brave, YouTube and selected players count even when browsing or paused. Unsupported apps and background playback can be missed. A 30-second card appears per two hours, with the viewing day resetting at 06:00 Nepal time. Instagram, Facebook, YouTube, TikTok, X and Reddit share one continuous 30-minute limit. Disable automatic tracking and revoke Usage Access if you do not want this feature. The app has no internet permission and does not save app names, page addresses or history. It saves local settings, counters, position and timer progress.

## Changes in 1.1

Version 1.1 introduced a separate app ID and signature from 1.0. Settings from 1.0 do not transfer. This build has no Internet permission. The timer uses Android usage events, not screen contents. Time includes paused video or messaging within a supported app. Switching among supported apps keeps the streak. Leaving the group, locking, or restarting the service resets it. Device-specific delays and multitasking may affect detection.

1. Enable Track social and movie time and grant Usage Access. Preview angry Luna to test voice and display. The 15-second alert shakes a large fox on a red card. Spoken scolding uses an installed offline English text-to-speech voice at the current media volume. It does not change volume or bypass silence settings. Without a compatible voice you still get a visual reminder.
2. Surprise tricks cycle through spinning, dancing, munching a generated word, leaping, looking around and swaying. Wake Luna with a tap. Automatic tricks pause during focus, reminders, nighttime, low battery and naps. The trick button previews the next action.
3. Optional Reel helper requires tracking, Allow Reel sessions, and Android Accessibility → Luna Reel gestures. Accessibility grants the ability to perform gestures. This app listens for window changes and does not request screen content. If your phone restricts this feature, leave it off. On an Instagram Reel in portrait, hold Luna until the session message appears. Up to three upward swipes follow at 20-second intervals. Tap Luna to cancel. Stop before navigating elsewhere within Instagram because Luna cannot distinguish Reels from messages or feeds. Sessions also stop when another app takes over, the device locks or an alert appears. Turn off the accessibility service when you no longer want gestures.

## Rebuild

Use Linux, Java 21, zip and Android SDK platform 35. Set SDK to a directory with android-35/android.jar and android-15/ containing Android Build Tools 35.0.0 (or symlink those directories). In $SDK/kt place Kotlin compiler-embeddable, stdlib and script-runtime 1.9.24, kotlin-reflect 1.6.10, JetBrains annotations 13.0 and trove4j 1.0.20200330 as JARs. Name the stdlib file kotlin-stdlib.jar. Run bash test.sh. Set KEYSTORE to your own keytool-generated keystore and KSPASS to its password in your environment. Run bash build.sh. The APK goes one directory above this folder. No signing key is distributed. A different signing key requires uninstalling the previous build before installation, clearing local settings.

Tested JVM scheduling rules and verified the APK signature, manifest, alignment and sprite checksum. A phone is still needed to check UI, voice, permissions, app usage reporting, swipes, reboot behavior and battery use.

## License

The source code and associated documentation are licensed under the [MIT License](LICENSE). Jagdish Sah reserves all rights to [Luna’s artwork](ARTWORK.md), including the sprites and icons bundled with the apps.
