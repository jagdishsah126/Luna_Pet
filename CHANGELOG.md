## Luna Fox 1.4.2 · Learn without being scolded

- Right-click → Reminders → YouTube lecture pass · 60 min temporarily excludes recognized YouTube titles from the continuous social timer. It expires automatically, can be ended early, and does not persist across launches. Other recognized social feeds still count.
- Ambiguous titles naming another recognized feed are not exempt. This is an explicit study pass, not an automatic lecture detector. Water, bedtime and viewing reminders are unchanged.
- Added regression tests for title classification, expiration, cancellation and the 30-minute streak boundary. Existing movement and bedtime package checks remain.

Quit Luna and install with `sudo apt install ./luna-fox_1.4.2_amd64.deb`. X11 / x86-64. Android unchanged.
