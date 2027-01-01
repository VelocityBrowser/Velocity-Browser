# Velocity v0.1.40

### Velocity Flow
- Refined Liquid Glass with a cleaner browser frame, a subtle pointer-responsive tab reflection, and circular sidebar controls. Added eight native frame materials for 14 choices, with matching light/dark local-page and CAD palettes.
- Added always-visible horizontal tabs, adjustable left/centre/right placement, direct sidebar tools, reorderable app shortcuts and a collapsible dock.
- Fixed empty title-bar dragging and double-click maximise/restore without intercepting tab clicks, tab dragging or window controls. Centred the active-tab indicator and aligned search suggestions with the address field.

### Your start page
- Customise the start page directly: drag, resize and remove widgets, snap elements into available space, and arrange app docks.
- Choose from five illustrated layouts: Focus, Classic, Launchpad, Workspace and Pulse. Preview before saving; keep your wallpaper, bookmarks and saved websites.
- Added clock/date, local notes and to-do widgets, and improved shortcut artwork.

### Browsing and resource management
- Added an expandable Spotify overlay that leaves the active website visible, with hide, wider-view and open-in-tab controls.
- Refined background renderer and tab memory management, local tab search, and website permission controls.
- Added experimental YouTube Lite player view with playback-position preservation and fallback to normal YouTube when embedding fails.
- Velocity Web Themes are installed but opt-in by default; existing explicitly selected browser themes and custom frame preferences are preserved.

Built in Rust with Microsoft WebView2 for 64-bit Windows 10 and 11. The experimental player and extension features still depend on website/runtime compatibility. Standalone builds may show Windows publisher warnings while public code signing is unavailable.
