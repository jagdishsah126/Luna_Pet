# Linux 2.0.0 beta 4

- Every companion has 46 shuffled text-only click reactions, including original expressions and encouragement; separate click and spontaneous text decks avoid immediate repeats.
- Random trick and random appearance actions in the right-click menus. Independent automatic toggles persist across restart.
- Mood-aware randomized trick intervals and occasional charm shuffles, with no automatic resize, movement-speed changes, voice or network requests.
- Existing study, chase, sleep, fullscreen, low-power, reminder and Quiet-mode priorities preserved. Explicit fixed charms disable automatic appearance changes.

# Linux 2.0.0 beta 3

- Seven true-size presets (60%–200%) and six movement-speed presets (50%–200%) in the right-click menu.
- Resize the visible pet and input region together; keep movement, pursuit, games, window tricks, speech bubbles and work-area boundaries size-aware.
- Speed applies to exploration, following, chase movement and climbing without altering reminders or focus durations.
- Settings persist, and existing size and faster-exploration preferences migrate. Existing companion artwork and journals remain unchanged.
- Regression coverage for preset migration, clamping, speed ratios and live resize/restart on X11.

# Linux 2.0.0 beta 2

- Optional, independent Alya and Mahiru slots for privately imported PNGs; guest slot and existing journal IDs stay unchanged.
- Separate greetings, offline replies, friendship, moods, study history and live sprite replacement.
- Private artwork is not included in source or installers; import a portrait or an 88-frame animation sheet locally.
- Regression tests cover both slots, missing artwork, selection, local chat and distinct journals.

# Linux 2.0.0 beta 1

- Four companions and an imported guest, with separate local journals, animations, mood-driven activities, friendship and focus routines.
- Editable name and optional birthday. Updated spoken alerts, reminder cards and greetings.
- X11 window play, adjustable size, sparkles, optional work-app reactions.
- On-demand GTK lounge with local replies, optional voice and opt-in model connections. Session keys stay in memory.
- Branch-specific verification and installer snapshot. Stable and Android builds are unchanged.

## Unreleased · desktop login reliability

- Start at login stays off on a new installation. The menu recognizes `Hidden=true` in Luna's ordinary user autostart entry (including a disable from Xfce), instead of treating any existing file as enabled.
- An explicit toggle updates only the entry's Hidden setting, preserving other fields. Customized commands, desktop filters, ambiguous entries and symlinks are left alone with a system-settings message. No changes to current installed packages or Android.
- Tests use isolated temporary directories; virtual X11 package tests are unchanged. Actual desktop login remains a real-device check.

## Luna Fox 1.4.2 · Learn without being scolded

- Right-click → Reminders → YouTube lecture pass · 60 min temporarily excludes recognized YouTube titles from the continuous social timer. It expires automatically, can be ended early, and does not persist across launches. Other recognized social feeds still count.
- Ambiguous titles naming another recognized feed are not exempt. This is an explicit study pass, not an automatic lecture detector. Water, bedtime and viewing reminders are unchanged.
- Added regression tests for title classification, expiration, cancellation and the 30-minute streak boundary. Existing movement and bedtime package checks remain.

Quit Luna and install with `sudo apt install ./luna-fox_1.4.2_amd64.deb`. X11 / x86-64. Android unchanged.
