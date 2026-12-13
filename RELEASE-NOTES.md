# Velocity 0.2.17

## Automatic updates
- With automatic updates enabled, download verified direct executable updates in the background and apply them automatically when Velocity is closed normally.
- No Run, Install or Restart to update action in Velocity is required for subsequent direct updates. The browser stays closed until the user next opens it. There is no forced restart during browsing.
- Keep manual download and installation controls when automatic updates are disabled, and for legacy installer-only releases.
- Preserve the existing browser profile, verify SHA-256 and size before replacement, and keep the immediately previous executable for recovery. Defer updates if the profile cannot be saved, the download is incomplete or replacement fails.
- Windows security protections remain enabled; unsigned executables may still display Windows security warnings. Version 0.2.16 requires a final manual in-app update to obtain this feature.

The memory saver improvements from 0.2.16 are retained.
