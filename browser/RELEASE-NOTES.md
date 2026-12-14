# Velocity v0.1.3

## Downloads
- Added a built-in Downloads page and toolbar indicator, with file locations, download start and completion status, and access to the Downloads folder.
- Active downloads are protected from automatic tab unloading. Download status is shown rather than live byte-by-byte progress.

## Sidebar and reading
- Hide or restore the sidebar using the toolbar toggle; native website bounds are resized to match.
- Add and remove website shortcuts using the sidebar plus button, with presets for YouTube, Netflix, Spotify, Gmail, Google Maps and Discord.
- Reading mode extracts readable page text and offers read-aloud, pause, resume and stop with available local speech voices.

## Zoom and media
- Native Ctrl + mouse wheel zoom, with per-site zoom preferences saved across restarts.
- Click the tab speaker to mute and pause media or unmute. Eligible muted background tabs can be unloaded by the existing performance policy.

## Tab management
- Increased the logical tab limit to 4096 and added a 24-live-renderer admission budget. New website tabs may be queued unloaded when the budget is reached.
- Existing session data, bookmarks, profiles, performance protections and automatic updates are retained. The renderer budget reduces memory pressure but does not guarantee crash-free browsing with arbitrary sites or tab counts.

This release retains the normal WebView2 browser engine. The independent experimental engine is unaffected. The preview Windows CI build passed; live download, narration, zoom and 512-tab stress testing have not been independently verified.
