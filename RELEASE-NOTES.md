# Velocity 0.2.25

## Default browser fix
- Make default opens the native Windows Settings URI using ShellExecuteW rather than invoking File Explorer.
- Notify Windows that new protocol associations are registered before opening the app-specific Default apps page; fall back to the general page if the native launch fails.
- Add an Open Windows settings button for manually selecting Velocity and a Refresh button to check the current HTTP and HTTPS selection.
- Windows still requires the user's confirmation and no other default associations are modified.

Standalone distribution, automatic updates and existing browser profile data are unchanged. Windows build and interactive Default apps testing are required.
