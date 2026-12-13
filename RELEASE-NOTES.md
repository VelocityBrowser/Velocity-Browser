# Velocity 0.2.16

## Memory optimisation
- Default sleep delay is one minute on new profiles. Existing configured delays are retained.
- Gaming mode unloads eligible quiet inactive pages after the sleep delay, and RAM pressure can release eligible pages after 30 seconds. Disabled tab sleeping remains respected. Tabs reload when selected; their URL is retained, but live page state and navigation history can be lost.
- Active and pinned tabs, known communication/media sites, playing media, edited forms and pages with embedded content are protected by conservative checks. The checks cannot guarantee detection of all unsaved state.
- Close the hidden extension-management renderer when no extensions remain.
- RAM targets are advisory, not hard limits. Actual memory depends on websites, Windows and WebView2. No artificially reduced RAM readings.

## Setup-free updates
- New releases include both Velocity.exe and the original installer. Version 0.2.16 and newer prefer the executable, check size and SHA-256, and replace the installed executable on restart with a rollback copy during launch.
- No setup wizard for direct updates; Windows security warnings may still appear for unsigned builds. Existing browser data stays in its original profile.
- Older versions use the existing installer updater for this transition release. New installations still use Setup.exe.
- GitHub Actions verifies both release assets before publishing. Automatic checks remain every 15 minutes.
