# Velocity v0.1.4

- Customise built-in and website sidebar shortcuts; the add button follows the shortcuts, with favicons and built-in service icons.
- Move start-page customisation to the upper-right and size wallpaper to the visible page area.
- Compact toolbar and selected-text read-aloud overlay using local speech voices.
- Lightweight zoom indicator and deferred profile saves rather than rebuilding the interface on every scroll step.
- Native Save As prompt, download progress flyout, cancel and pause/resume controls.
- Avoid initial about:blank history entries.
- Reinitialise video ad acceleration on navigation and document readiness. Optional Twitch ad-domain blocking and best-effort acceleration of explicitly identified ad playback. Server-side stream ads may remain; neither service is guaranteed.
- Preserve the normal WebView2 engine, existing profiles, automatic updates and experimental engine branch.

Windows CI and live browsing tests are required; native dialogs, playback and site-specific ad handling have not yet been manually verified.
