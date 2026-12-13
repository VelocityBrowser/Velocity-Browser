# Velocity 0.2.20

## Detachable website tabs (Windows)
- Drag an HTTP or HTTPS tab away from the tab strip and release it to open a separate native window. The existing website renderer moves instead of opening a duplicate page, preserving its live page state when already loaded.
- Right-click a website tab and choose Move tab to new window as an alternative. Detached windows have an address/search field, back, forward, reload and Return tab controls.
- Detached tabs share the existing profile and browser history. They are excluded from the main tab list and memory saver while detached. Close a detached window to close its tab, or use Return tab to move it back without a reload.
- This is the first detached-window implementation: secondary windows hold one website tab, internal pages cannot be detached, and dragging a tab back into the strip is not yet supported. Use Return tab instead. Window layout is not restored; saved tabs restore in the main window.

Automatic updates and earlier browser improvements remain available.
