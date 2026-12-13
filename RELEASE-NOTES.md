# Velocity 0.2.24

## Default browser
- Settings → Default browser now has a Make default button, a status display and a Refresh button.
- Register the current executable as a per-user HTTP/HTTPS handler, then open Windows Default apps for the user to confirm. No administrator rights or forced changes to Windows defaults.
- Open external web links from Windows in a new tab. If Velocity is already running, forward the request to the existing profile instance instead of starting a second browser.
- Keep Velocity.exe in a permanent folder. If it is moved, repeat registration. Local HTML file associations are not supported.

Standalone downloads, automatic updates and the existing browser data location are unchanged. Windows build and real default-app selection/launch testing are required.
