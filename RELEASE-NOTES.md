# Velocity 0.2.14

## Updates
- Automatically download and verify stable releases in the background (can be disabled in Settings).
- Install updates directly from Velocity without locating a downloaded file.
- Preserve existing browser data and show release notes.
- Signed releases can use a publisher-certificate-pinned restart upgrade when configured; unsigned releases retain normal Windows installer prompts.

## Performance
- YouTube memory saver unloads eligible paused background tabs after 20 seconds (10 seconds above the RAM target), retaining the tab and current URL.
- Optional maximum savings pauses background YouTube videos first. Off by default; pinned tabs, active tabs and YouTube Music remain protected.
- Memory targets remain advisory; unloaded pages reload and may lose playback position or other page state.
