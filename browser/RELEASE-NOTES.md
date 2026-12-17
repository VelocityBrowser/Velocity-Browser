# Velocity v0.1.28

- Improved signed Chrome extension downloads with the installed WebView2 version, Chrome/Chromium download fallback, retained input, and clearer download and installation errors. Permissions are reviewed before loading compatible Manifest V3 extensions.
- Open a supported extension's declared interface or options from the extension manager or pinned button in a separate tab. Native Chrome action popups and some Chrome APIs remain unsupported.
- YouTube and Twitch acceleration now attempt 15× on recognised ads, reduce speed when unsupported or stalled, and restore ordinary playback afterwards.
- Twitch blocking now covers supported worker requests on current WebView2, and hides explicit display advertising. In-stream ads stitched into the live video may remain; normal stream URLs are not blocked.
