# Velocity 0.2.22

## Windows application icon
- Load the existing transparent multi-size ICO directly from the executable's native Windows icon resource instead of converting raw RGBA pixels at runtime.
- Apply the native icon to the title bar and taskbar for both main and detached windows.
- Add regression checks for small icon frame alpha values, transparency masks and Windows resource loading.
- The approved logo artwork, website branding, update mechanism and existing browser data are unchanged.

Windows taskbar rendering still requires visual confirmation on a running installation.
