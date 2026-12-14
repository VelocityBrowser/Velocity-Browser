# Velocity v0.1.12

- Added a BeanCat button at the bottom left of the start page with a compact built-in MP4 player. Import the original MP4 once to play directly without TikTok or Discord. The linked clip was not accessible as a standalone media file, so it is not bundled in this build. The file is stored locally per profile; native media byte ranges support seeking.
- Added compact, field-anchored saved-account suggestions on username/email and password clicks or focus. Selecting an account fills only the corresponding field using the existing exact HTTPS origin, current-document and empty-field checks. Supports two-step login pages without restoring the removed toolbar key button. No automatic submission or secret exposure to the browser chrome.
- Dismiss suggestions on outside clicks, scrolling, Escape, navigation or tab changes. Native WebView2 password autosave and Windows Credential Manager remain enabled according to existing settings.
- Windows playback and live-site autofill need runtime validation. No video or password is uploaded by these features.
