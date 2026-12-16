# Velocity v0.1.16

- Fix stale Back and Forward buttons on YouTube videos, Shorts and other single-page websites by listening to native WebView2 history and source changes.
- Keep the address bar, saved tab URL and browsing history synchronised with same-document navigation.
- Query the renderer's current navigation capabilities before executing Back or Forward instead of relying on cached state.
- Preserve native site history semantics and the startup improvements from v0.1.15.
