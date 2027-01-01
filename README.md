# Luna Fox 1.4.2

[Download luna-fox_1.4.2_amd64.deb](https://github.com/jagdishsah126/Luna_Pet/releases/download/laptop-v1.4.2/luna-fox_1.4.2_amd64.deb) · [SHA-256](https://github.com/jagdishsah126/Luna_Pet/releases/download/laptop-v1.4.2/SHA256SUMS) · [All platforms](https://github.com/jagdishsah126/Luna_Pet)

An independent offline desktop pet using Luna's original sprite sheet. No ChatGPT connection, microphone, cloud service or AI model. Reactions use local rules and the existing nine animation sequences and sixteen gaze directions.

## Linux Mint 21 or 22, XFCE, X11, Intel/AMD 64-bit

Quit any running copy of Luna before upgrading. Existing preferences are read automatically. Open the .deb in Mint's package installer or, from its download folder, run

    sudo apt install ./luna-fox_1.4.2_amd64.deb

Launch Luna Fox from the applications menu (Games), or run `luna-fox` in a terminal. Right-click Luna to choose how she moves. One instance runs per user. To test without installing, extract the source archive, enter Luna and run `bash build && ./luna-fox` after installing the build tools below. Start at login needs the installed package.

## Bedtime and reliability in 1.4.1

From 22:30 through 05:59 Nepal time, Luna rests instead of automatically roaming, following your mouse, starting tricks or sampling the screen. A trick already in progress can finish, and explicitly started games and study sessions retain priority. Bedtime reminders continue on their existing schedule. At 06:00, automatic movement resumes using your saved preferences. Manual Sleep remains separate. Starting a study session or a chase no longer erases your exploration setting.

The installer includes the MIT and reserved-artwork notices. The release is built by GitHub Actions; the exact package tested there becomes the downloadable installer.

## Explore in 1.4

Luna picks a new destination in a different horizontal and vertical third of the current monitor. She pauses, looks around, then sets off again. The work area excludes the desktop panels. Right-click to pause exploration, follow your mouse or choose a new destination. Use **Preferences → Faster exploration** to switch speeds. Sleep, low battery, study mode and fullscreen take priority. The previous movement preference is retained on upgrade.

**Explore colours & shapes (sample screen)** starts visual exploration. It is off until selected. While exploring, Luna samples the visible X11 work area in memory when selecting destinations, at most once every six seconds. The frame is reduced to a coarse colour mask and discarded. No screen image is saved, uploaded or sent to an AI model. Select **Disable screen sampling** to return to random exploration. The preference is saved when you change it.

Luna prefers isolated heart silhouettes and flower-like shapes with several petals. She also investigates bright red and blue patches and avoids returning to the same spot immediately. She may confuse icons for flowers or miss small, low-contrast, multicoloured or photographic objects. Try a large red heart on a plain background. Playful or Balanced mode enables discovery reactions.

### Release checks

The laptop workflow runs on pushes and pull requests targeting this branch. It compiles a clean Rust executable, runs the unit tests, builds a Debian package and tests the extracted binary in a virtual X11 display. Publication requires a passing source-build job, a new version and a matching SHA-256 checksum. The published .deb is the same artifact produced and smoke-tested by CI, not a separately committed binary. Archived 1.2–1.4 installers remain unchanged. The test-only clock override is not compiled into the release.

## New in 1.3

**Follow my mouse** switches from exploration to mouse pursuit. Luna moves in two dimensions and stops about 120 pixels from your pointer. Right-click → **Stay here** parks her. Clicking or dragging pauses pursuit for five seconds. Explore whole screen resumes two-dimensional travel. Study mode, sleep, fullscreen and low battery pause pursuit.

**Tricks** includes spinning, dancing, bouncing, a gaze sweep and eating words from her own bubble. Luna never edits other apps or reads your clipboard. New installations start in Playful mode. Existing mode preferences are kept. Use Preferences to switch among Quiet, Balanced and Playful.

**Reminders** includes Preview angry Luna, Mute scolding and Stop social timer. A 15-second reminder follows 30 continuous minutes on recognized Instagram, Facebook, YouTube, Reddit, X or TikTok tabs. Once per second Luna checks the active browser title in memory on Brave, Chromium, Chrome and Firefox. It resets outside matching tabs. A paused lecture can count, and custom titles can be missed. For a genuine lecture, choose **Reminders → YouTube lecture pass · 60 min**. Recognized YouTube titles are temporarily excluded from the continuous social streak; other recognized feeds still count. End the pass early from the same menu or let it expire. It does not verify content, persist on quit, or disable water, bedtime, or viewing reminders. It does not cancel a reminder already queued. No browsing data is written or sent. Speech uses eSpeak NG at system volume.

### Optional Brave Reel helper

After installation, open `brave://extensions`, turn on developer mode and choose Load unpacked. Select `/usr/share/luna-fox/brave`. Alternatively use this branch’s brave folder. Pin Luna Reel Break. Click its icon on Instagram Reels to start up to three advances at 20-second intervals. Click Stop to cancel. Leaving the tab cancels the session. It uses activeTab and scripting only after your click. It checks for playing video and a scrollable container, so Instagram layout changes may prevent scrolling. No login information or network access is needed by the extension.

## Reminders in 1.2

Launch Luna, right-click and select Start at login to have her run on future logins. Reminders run locally only while Luna runs. Quiet mode, manual pet sleep and fullscreen do not suppress the timed cards. The cards are centered on the pointer monitor and have no skip control. Keyboard and mouse input goes to the app underneath, so take care when clicking. Reminders due together queue up.

- Every 30 minutes from launch, an 8-second water card appears. On the hour of runtime, a 10-second water and study card replaces it. These intervals pause in suspend and start fresh on relaunch. Preview study reminder shows the actual card and advances the sequence without changing deadlines. The offline rotation has 24 original quotes paired with 10 prompts, making 240 distinct combinations.
- At 22:30 Nepal time and every ten minutes through 05:50, Luna appears for 8 seconds with a sleepy expression. She also dozes between interactions. The clock uses UTC+05:45 even if your PC uses another timezone.
- After every two cumulative hours of viewing, a 30-second card appears. The counter rolls over at 06:00 Nepal time so midnight does not split a late movie. Viewing time on the menu shows your current progress. Start manual movie timer counts all running time, even in other apps, until stopped or Luna exits. It never counts twice.
- Automatic mode checks the foreground X11 application class. It recognizes Brave, VLC, Celluloid, mpv, Xplayer, Totem, Parole, SMPlayer, Haruna, Kodi, Dragon Player, Kaffeine and Bomi. When possible it checks local MPRIS playback status every eight seconds. Without playback status, recognized desktop players count foreground time even if paused. Brave requires media status or manual mode. Browser audio, lectures, other Chromium sessions or background tabs can be mistaken for movies. The viewing timer does not store page titles, URLs, history or filenames.
- The local reminders file in the configuration folder keeps the quote index, viewing day and accumulated seconds. The viewing counter saves roughly every 30 seconds and at normal exit.

## Activities from 1.1

Right-click Luna to open the menu.

- Chase pointer starts a 30-second game on the current monitor. Move the pointer away between catches to score again. Luna stays where she finishes. End chase stops early. Middle click makes her jump outside study mode.
- Study together starts a 25-minute quiet session. Click for remaining time. At the end she jumps and shows a short break reminder. End study session cancels it. Starting a chase replaces study and vice versa. Timers end on quit. If fullscreen hides Luna, an expired timer is shown on return.
- Check in shows the score, study time or reaction mode and battery state. Unknown is normal without a supported laptop battery.
- Give a snack cycles through three responses. For ear scratches, move gently back and forth over her face. Arriving quickly near her can surprise her. Allow seven seconds between reactions.
- Cycle Balanced → Playful → Quiet. Balanced offers spontaneous activities about every 25 seconds. Playful tries every 10–17 seconds. Quiet suppresses unsolicited gestures and greetings. Mute automatic messages keeps gestures. Explicit actions and timer results still show text.
- Local time selects the launch greeting. Outside exploration, she naps after 120 seconds of pointer inactivity. She greets you on waking in Balanced and Playful. Keyboard activity is not monitored.
- During ordinary use Luna checks the first supported system battery in /sys/class/power_supply every 30 seconds. At 20% or lower while discharging, automatic walking stops and the animation rate falls. Plugging in or completing a charge triggers a reaction when detected. Explicit games can still run.
- Mode and automatic messages are saved alongside the original preferences.

## Controls

- Click Luna to wake her and wave. Drag her to reposition and briefly pause movement.
- Right-click her fur to jump, think, inspect, ask, droop her ears or wave.
- Explore whole screen moves across both axes and is enabled by default for new installations. Choose Follow my mouse or Stay here to change movement.
- Watch pointer turns her head in 16 directions. Three seconds after motion stops she returns to idle. No pointer location history is stored.
- She closes her eyes after 120 seconds without pointer movement and wakes on movement. Manual Sleep lasts until you click her or select Wake up.
- Start at login is optional and initially off. Choose Disable start at login to undo. Menu choices save her location, walking and pointer preferences.
- Fullscreen apps reporting the standard X11 fullscreen state automatically hide Luna and pause animation. Borderless windows may not signal fullscreen.
- Quit Luna closes her. If she is unreachable, use `pkill -x luna-fox` and rename ~/.config/luna-fox/settings before reopening. For smooth transparency, enable XFCE Settings → Window Manager Tweaks → Compositor. With compositing off, Luna uses a shaped outline.

## Remove

Disable start at login and quit Luna, then run `sudo apt remove luna-fox`. User preferences remain in ~/.config/luna-fox. The optional login entry is ~/.config/autostart/luna-fox.desktop. If XDG_CONFIG_HOME is set, it replaces ~/.config.

## Build

On Mint 21/22 x86-64 install rustc (1.63 or newer), build-essential, dpkg-dev and the GTK 3 runtime. Run `bash build` for the binary and unit test or `bash package` for a Debian package in the parent directory. The build uses rustc directly and calls GTK 3, GDK, Cairo, GLib and X11 via C ABI. No Cargo downloads. Keep luna.png beside the executable. The autostart .desktop file targets /usr/lib/luna-fox/luna-fox.

## Test notes

Built on Debian x86-64. Tested in Xvfb with xfwm4, including the right-click menu, chase, and study mode. Battery checks used simulated system files. The timer expiry test used a shortened interval in a separate test build. The reminder tests used a simulated VLC MPRIS session, a foreground X11 test window, scheduling unit tests and the live study preview. Linux Mint, Brave, a real media player and a physical battery were not tested.

## License

The source code and associated documentation are licensed under the [MIT License](LICENSE). Jagdish Sah reserves all rights to [Luna’s artwork](ARTWORK.md), including the sprites and icons bundled with the apps.
