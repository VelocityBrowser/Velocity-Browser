# Velocity 0.2.15

## Browser migration
- Import all valid unique history URLs and bookmark links available in the selected browser profile, without the previous 500-history and 5,000-bookmark limits.
- Keep imported history when browsing; searchable history and bookmark lists use 100-entry pages.
- Process the full password CSV without a fixed row cap; existing, unsupported and invalid entries are skipped. Passwords remain in Windows Credential Manager, separate from native autofill.
- Import URL text files as unloaded tabs, subject to the existing 200-tab limit.
- Imports are local and leave the source browser untouched. History is unique URLs, not a timestamped visit archive. Bookmark folders are flattened. Cookies, sessions, extensions, passkeys, payment data and browser settings are not copied.

## First-time setup
- A five-step welcome wizard opens automatically on a fresh profile after installation. Choose theme, search engine, cursor lighting, privacy controls, memory target and automatic update downloads.
- Detect local Opera GX, Opera, Chrome, Edge, Brave and Vivaldi profiles; import selected bookmarks and history without manually locating the folder. Manual folder selection, password CSV and tab URL-list imports remain available.
- Skip setup or reopen it from Settings → On startup / Import browser data. Existing installations keep their preferences and do not automatically repeat onboarding.

## Migration reliability fixes
- Detect additional Opera GX profile locations, including nested side profiles; choose an exact folder if multiple profiles are present.
- Show detected profile and imported entry counts, clearer history errors, password import results, and manual fallback instructions.
- Accept semicolon-delimited password CSV exports in addition to standard comma-delimited files.
- Save local profile changes using a temporary file and replacement; report persistence failures instead of silently ignoring them.

- Browser-specific transfer instructions now cover Opera GX, Opera, Chrome, Edge, Brave and Vivaldi. A separate guide selector also explains Firefox password CSV export (Firefox profile import is not supported). The instructions adapt to the selected source and are available in setup and Settings.

## Customisable Speed Dial and installer launch
- Add, edit, remove and reorder up to 100 Speed Dial website shortcuts. Choose a custom tile colour, drag tiles to reorder, or use Settings → Speed Dial. Restore the six default shortcuts if desired. Changes persist locally, including an intentionally empty list.
- The installer’s checked-by-default Launch Velocity option passes a first-install setup flag. New profiles and existing profiles that have never completed the new wizard see onboarding on launch; completed profiles retain their data and skip repeated setup. Skipping or completing onboarding persists the choice.
