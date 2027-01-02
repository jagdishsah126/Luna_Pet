## Luna Play 1.2.4 · Stable for Android 8+

This publishes the existing owner-signed 1.2.4 APK, not a rebuilt APK or the 2.0 beta. Version 1.2.4 restores the ongoing notification after dismissal when **Keep notification when Luna rests** is enabled. Local reminders, the garden, the 25-minute focus timer and bedtime remain offline. No Internet permission in 1.x.

- APK: `Luna-Fox-Android-1.2.4.apk`.
- Source: commit `5f6af22264110ec4a8d3a65d3cddaa1abc0281bf`.
- SHA-256: `2a11bd614bad9ccf96c184147514567c28712a731e2359e4511f800919fb211b` (also in `SHA256SUMS`).
- Signing certificate SHA-256: `d407fed518369ce7f219ac61586a60b39c5a8bb12f0a19ff1b0b139b7cc60df3`.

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

### A quiet companion

Luna gets sleepy at 22:30 Nepal time. Existing reminders run locally while unlocked; no lock-screen alerts. The stable app is separate from the 2.0 chat preview.

Physical Android compatibility beyond the existing record is not newly verified by this release.
