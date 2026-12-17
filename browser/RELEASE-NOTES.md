# Velocity v0.1.30

- Extension toolbar actions open in a compact native popup over the current page, instead of creating a full browsing tab. The popup follows the extension's content within safe size limits and closes on focus loss or Escape.
- The puzzle-piece button opens a compact Velocity-styled extension menu with pin controls, extension actions and links to Manage extensions and the Chrome Web Store.
- Restore supported installed PNG extension icons to the toolbar and menu. Options pages still open in regular tabs.
- Web Store installation and permission verification remain unchanged. Popup hosting is provided by Velocity; some Chromium extension APIs, including tab-specific functionality, may remain unavailable in WebView2.
