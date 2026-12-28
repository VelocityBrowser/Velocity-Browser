# Velocity for Chrome (preview)

Two independent Manifest V3 packages, install either or both:

- `velocity-frost-theme`: static, lightweight blue–green glass-inspired Chrome theme. Chrome's native frame only allows theme images and colours; true translucent/refraction effects and custom window geometry aren't supported. Remove it from Chrome Settings > Appearance.
- `velocity-companion`: optional YouTube skip and ad-speed controls, and Twitch acceleration, with a small Frost Glass popup. It has no background worker and only runs on YouTube/Twitch. It doesn't block YouTube requests or intercept site enforcement. 15× is the requested rate, not guaranteed; playback can fall back when videos buffer or do not permit it. No external requests or data collection.

Extract the ZIP, open `chrome://extensions`, enable Developer mode, choose Load unpacked, and select each desired folder. Keep them on disk. If Chrome won't load the theme unpacked, use the packaged theme through Chrome's supported theme installation flow once published. No Chrome Web Store release has been made.

Development: `adblock.js` is mirrored from `browser/ui/adblock.js`. Keep it in sync when changing video controls. Test with Node and a real Chrome profile before distributing.
