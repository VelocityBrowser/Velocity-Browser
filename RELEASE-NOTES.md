# Velocity 0.2.15

## Browser migration
- Import all valid unique history URLs and bookmark links available in the selected browser profile, without the previous 500-history and 5,000-bookmark limits.
- Keep imported history when browsing; searchable history and bookmark lists use 100-entry pages.
- Process the full password CSV without a fixed row cap; existing, unsupported and invalid entries are skipped. Passwords remain in Windows Credential Manager, separate from native autofill.
- Import URL text files as unloaded tabs, subject to the existing 200-tab limit.
- Imports are local and leave the source browser untouched. History is unique URLs, not a timestamped visit archive. Bookmark folders are flattened. Cookies, sessions, extensions, passkeys, payment data and browser settings are not copied.
