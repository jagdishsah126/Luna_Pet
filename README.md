# Luna Fox 2.0 · Linux beta

A desktop companion for Linux Mint XFCE on X11, with four bundled characters, a guest portrait, two optional private anime companions and optional model chat. Luna works offline on first launch. Only the chat panel can contact a model.

![Luna the fox, Pipal the red panda, Tara the rabbit and Kalo the cat](preview/companions.png)

[Download the archived amd64 beta](https://github.com/jagdishsah126/Luna_Pet/tree/linux-v2/preview) · [Checksum](preview/SHA256SUMS) · [Tested source commit](preview/SOURCE) · [Stable Linux branch](https://github.com/jagdishsah126/Luna_Pet/tree/laptop)

Quit any running Luna first. This beta upgrades the existing luna-fox package in place and reads your previous settings. Open the downloaded file in Mint's package installer or run this from Downloads.

    sudo apt install ./luna-fox_2.0.0~beta4_amd64.deb

The archive is updated after CI passes. Private Alya and Mahiru slots require beta 2 or later; earlier beta packages remain available. Size and speed presets require beta 3; randomized reactions and automatic variety require beta 4.

Launch **Luna Fox** from the applications menu and right-click the pet. Choose **Companions · profile & chat…**. Enter your preferred name in place of Jagdish, choose a companion, then press **Save & switch**. A blank name becomes “friend”. Changes apply within a few seconds. Switching waits until a study session or chase ends. Birthdays are optional and use MM-DD on the computer's local date.

## Who keeps you company?

| Companion | Favourite activity | Personality |
| --- | --- | --- |
| Luna | Exploring for hearts and bright colours | Gentle and inquisitive |
| Pipal | Bouncing and chasing snacks | A red panda fond of momo |
| Tara | Watching the sky and dancing | A patient moon rabbit |
| Kalo | Looking around and spinning | A dry-witted midnight cat |

Use **Import PNG** for one guest slot. Choose your own visible portrait up to 4096 pixels per side or a 1152 × 1716 sprite sheet with eight columns and eleven rows of 144 × 156 frames. Use a transparent background. Portraits bob and flip as a unit. Full sheets use idle, two walking directions, wave, jump, droop, ask, think, inspect and two rows of pointer gaze. Every cell needs visible pixels. A replacement guest shares the guest journal.

### Private anime companions

Alya and Mahiru are optional named slots, not bundled artwork. Select one in **Companions**, then choose **Import PNG…** and import your own transparent portrait or animation sheet (1152 × 1716 PNG). Press **Save & switch**. Repeat for the other character. Each has separate friendship, mood, local chat replies and study records (memory-5 and memory-6). Replacing a local sheet keeps its journal. An ordinary portrait only bobs and flips; an animated sheet provides distinct poses. The app does not download or redistribute artwork. Use artwork you have permission to use and keep private assets out of public repositories. The guest slot and all existing companions remain unchanged.

- **Size** (right-click menu) offers 60%, 80%, 100%, 125%, 150%, 175% and 200%. The actual pet window and clickable region scale together; the bottom-center stays anchored where the screen permits.
- **Movement speed** offers 50%, 75%, 100%, 125%, 150% and 200%. It adjusts exploration, pointer-following, chase movement and the screen-edge climb without accelerating study, reminder or bedtime timers. Animation cadence stays unchanged. Both controls apply to every companion and survive restart. The old faster-exploration preference migrates to 150%.
- **Left-click** any companion to see a new short text reaction: expressions, original encouragement and character-specific lines. Each companion has 46 shuffled lines, with no repetition within a deck or across its refill boundary. Clicking works even with automatic messages muted; it does not speak aloud, and an active study session still shows the remaining time. The existing pat cooldown applies to friendship, not to reactions.
- **Appearance** picks an optional charm. Sun & moon sparkles turn from gold to blue at 19:00 local time and return to gold at 07:00. Choose **Random appearance now** for a different charm without changing size or speed. **Automatic appearance shuffle** chooses a new charm approximately every 90–240 seconds when the pet is available. Picking a fixed charm turns the automatic shuffle off.
- **Tricks → Random trick now** chooses a different local animation (wave, jump, droop, ask, think, inspect, spin, dance, word-eating, bounce or gaze sweep). **Automatic random tricks** selects mood-aware tricks at randomized intervals (20–45 seconds in Playful, 45–90 in Balanced). The interval can be longer if the pet is busy. Both automatic options default on, are saved, and pause in Quiet mode, focus, chase, sleep, low power, fullscreen and during reminders. Automatic random play never selects window-climbing, perch or peek. Disable either option independently.
- **Tricks** can perch above a window or peek beside it for 16 seconds. First select a non-maximized window with room around it. The pet follows that window until focus changes. Climb uses a screen edge. Click the pet to stop. These actions pause for low power, bedtime or study.
- **Preferences → React to work apps locally** enables occasional reactions to supported editors, readers, terminals and music players. The app uses X11 window classes locally. Reactions need 15 seconds in an app category and have a five-minute cooldown.
- **Companions** shows energy, joy, curiosity, boredom, friendship and activity counts. Each companion remembers completed focus sessions by starting hour. Finish two sessions in the same local clock hour to learn a study habit. The 22:30 bedtime still uses Nepal time.
- Pats contribute up to 12 friendship points, snacks up to 8, completed games up to 20, study up to 80, and chat interactions up to 10. The total stops at 100. These are local rules. Mood affects spontaneous actions as well as conversation.

## Quiet companion guardrails

Keep the 22:30 Nepal bedtime, quiet mode and local water, focus and screen-break habits. Chat is optional, user-initiated and brief; never make absence a loss, guilt the owner, or add engagement reminders. No new unsolicited chat or noise. Leaving the lounge or walking away is a successful outcome.

## Chat and voice

**Chat** starts with short offline keyword replies. Try “How are you?” or “Help me study”. Enable **Read replies aloud** for optional eSpeak NG speech. The spoken part is limited to 600 characters. Voice input is not recorded.

For a model, open **Connection**. Select OpenAI, Gemini, Anthropic, Ollama or **Custom**. Enter the exact model ID your provider offers, then the API key. Return to **Chat** and press **Send**. Only choose a server you trust. For Custom, enter the full OpenAI-compatible Chat Completions endpoint, including the path, before entering your key. Native Anthropic Messages has its own preset. Other protocols need a compatible gateway. Ollama uses a separate local server on port 11434 with a model you already have.

The key is masked and kept in memory only for this lounge session. Changing the endpoint clears it. Closing the lounge clears the key and conversation. Never put a real key in the repository. Remote connections require HTTPS. Localhost also allows HTTP without a key. Redirects are rejected. A failed request gives a labelled offline reply. Network timeouts and provider fees may apply.

The request includes the chosen model, character description, mood, current message and up to three prior exchanges. Names, birthdays, desktop pixels, window titles, study history and usage timers are excluded unless you type them yourself. Providers may store messages. Replies are displayed as plain text. No commands are executed.

**Local data** lives under ~/.config/luna-fox or the corresponding XDG_CONFIG_HOME directory. The profile-v2 file holds your name, optional birthday and selection. The memory-0 through memory-6 files contain counters, mood meters, a timestamp and hourly study totals. Guest imports are copies named guest-*.png. Optional private imports are private-alya.png and private-mahiru.png in the same local directory; neither is included in the installer. Quit before removing these files to reset the relevant data. Chat event markers contain no message text. The Python lounge runs only while open.

## Existing controls and Linux notes

## Bedtime and reliability in 1.4.1

From 22:30 through 05:59 Nepal time, Luna rests instead of automatically roaming, following your mouse, starting tricks or sampling the screen. A trick already in progress can finish, and explicitly started games and study sessions retain priority. Bedtime reminders continue on their existing schedule. At 06:00, automatic movement resumes using your saved preferences. Manual Sleep remains separate. Starting a study session or a chase no longer erases your exploration setting.

The installer includes the MIT and reserved-artwork notices. The branch includes the Debian package tested by GitHub Actions.

## Explore in 1.4

Luna picks a new destination in a different horizontal and vertical third of the current monitor. She pauses, looks around, then sets off again. The work area excludes the desktop panels. Right-click to pause exploration, follow your mouse or choose a new destination. Use **Movement speed** to switch speeds. Sleep, low battery, study mode and fullscreen take priority. The previous movement preference is retained on upgrade.

**Explore colours & shapes (sample screen)** starts visual exploration. It is off until selected. While exploring, Luna samples the visible X11 work area in memory when selecting destinations, at most once every six seconds. The frame is reduced to a coarse colour mask and discarded. No screen image is saved, uploaded or sent to an AI model. Select **Disable screen sampling** to return to random exploration. The preference is saved when you change it.

Luna prefers isolated heart silhouettes and flower-like shapes with several petals. She also investigates bright red and blue patches and avoids returning to the same spot immediately. She may confuse icons for flowers or miss small, low-contrast, multicoloured or photographic objects. Try a large red heart on a plain background. Playful or Balanced mode enables discovery reactions.

## New in 1.3

**Follow my mouse** switches from exploration to mouse pursuit. Luna moves in two dimensions and stops about 120 pixels from your pointer. Right-click → **Stay here** parks her. Clicking or dragging pauses pursuit for five seconds. Explore whole screen resumes two-dimensional travel. Study mode, sleep, fullscreen and low battery pause pursuit.

**Tricks** includes spinning, dancing, bouncing, a gaze sweep and eating words from her own bubble. Luna never edits other apps or reads your clipboard. New installations start in Playful mode. Existing mode preferences are kept. Use Preferences to switch among Quiet, Balanced and Playful.

**Reminders** includes Preview scrolling alert, Mute scolding and Stop social timer. A 15-second reminder follows 30 continuous minutes on recognized Instagram, Facebook, YouTube, Reddit, X or TikTok tabs. Once per second Luna checks the active browser title in memory on Brave, Chromium, Chrome and Firefox. It resets outside matching tabs. A paused lecture can count, and custom titles can be missed. For a genuine lecture, choose **Reminders → YouTube lecture pass · 60 min**. Recognized YouTube titles are temporarily excluded from the continuous social streak; other recognized feeds still count. End the pass early from the same menu or let it expire. It does not verify content, persist on quit, or disable water, bedtime, or viewing reminders. It does not cancel a reminder already queued. No browsing data is written or sent. Speech uses eSpeak NG at system volume.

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

## Build and verify

On Mint 21/22 x86-64 install rustc 1.63 or newer, build-essential, dpkg-dev, the GTK 3 and X11 runtimes, python3, python3-cairo, python3-gi and gir1.2-gtk-3.0. Run `bash build` or `bash package`. The latter writes a Debian package in the parent directory. The build renders Pipal, Tara and Kalo from cast.py. Keep the PNG files and lounge.py beside the executable. No Cargo or pip downloads are needed.

The linux-v2 workflow checks the Rust logic, exercises GTK in Xvfb, runs mock chat requests against loopback and checks the extracted desktop package. Only a push explicitly marked `[store-beta]` archives the tested installer on linux-v2. This workflow does not publish a stable release. Check real XFCE window decorations, power usage, speech output and your provider on your own machine. To return to the stable branch, quit Luna and install the previous trusted package using the package manager’s downgrade option.

## License

The source code and associated documentation are licensed under the [MIT License](LICENSE). Jagdish Sah reserves all rights to [Luna’s artwork](ARTWORK.md), including the sprites and icons bundled with the apps.
