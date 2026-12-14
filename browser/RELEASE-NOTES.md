# Velocity v0.1.5

- Replaced drawn sidebar service symbols with actual cached website favicons and build-time favicon snapshots for preset domains. Unknown sites show their captured tab favicon or a generic globe.
- Moved the new-tab button immediately after the tabs.
- Reduced video ad accelerator overhead by removing document-wide mutation watching, using a single polling timer, skipping available ads promptly and reducing speed when playback stalls. YouTube uses up to 4x and Twitch up to 1.5x for recognised ads; no guaranteed ad skipping, especially for live streams.
- Added an optional local arithmetic helper with calculation working and a Sparx Maths shortcut. It does not log in, scrape or submit assignments.
- Retained stable WebView2 engine and public updater. Runtime testing of media playback and fetched favicons remains required.
