# Velocity v0.1.37

- Added in-browser Microsoft Store update checks on startup and every 15 minutes.
- New update notification and Check for updates / Update now controls in Settings → Update and recovery.
- Store-managed installation uses Microsoft's native package update API and saves browser data before starting. Windows may prompt for permission and close Velocity to install the update.
- Standalone GitHub updates remain unchanged. Store availability and installation depend on the Microsoft Store delivering a newer eligible package.
