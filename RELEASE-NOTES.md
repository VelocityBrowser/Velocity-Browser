# Velocity 0.2.18

## Browser import
- The manual profile-folder picker opens at the selected browser's existing data root, using the current Windows account's AppData paths.
- Supports Opera GX, Opera, Chrome, Edge, Brave and Vivaldi; checks alternate known locations and prefers roots containing a usable profile.
- Select the root folder directly when it contains one discoverable profile, including Default. Multiple profiles still require explicit selection.
- If no standard location exists, use the relevant AppData directory as a starting point. Other Chromium browsers can still be located manually.
- Import errors now show the selected browser's own profile-path instructions.

Automatic updates and memory saver improvements from earlier versions are retained.
