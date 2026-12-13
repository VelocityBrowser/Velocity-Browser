# Velocity 0.2.26

## Theme-aware logo
- Keep the original transparent rounded-square artwork, and adapt its colours to the selected red, blue, purple or green accent inside the browser.
- Apply the same theme to the new-tab logo, startup screen, menu, top-left button and detached-window toolbar. The Windows executable and website retain the original red brand icon.

## Website fullscreen
- Listen for native WebView2 HTML fullscreen changes, including YouTube's fullscreen video button.
- Expand the active website to the full current monitor, hiding the browser chrome and using native borderless fullscreen. Restore the previous window mode and browser layout on exit.
- Support website fullscreen in detached windows, and allow the F11 shortcut to leave website fullscreen. Escape remains handled by WebView2.
- End main-window fullscreen on tab changes, navigation, closing the active tab or opening an internal page. Ignore stale renderer events and prevent inactive pages from taking over the main window.

Standalone downloads and automatic updates remain unchanged. Windows build and live fullscreen/theme testing are pending.
