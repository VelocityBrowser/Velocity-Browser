# Velocity v0.1.13

- BeanCat plays the bundled original MP4 directly when its start-page button is clicked, without any file picker, external website or network media request. Closing the player stops playback.
- Fixed the start-page content security policy to allow same-origin local video and a local Blob playback fallback, while external media and external connections remain blocked.
- The original MP4 must be present at browser/assets/beancat.mp4 to compile the release. CI verifies its SHA-256 and byte count; the executable includes those exact bytes.
- Existing saved-login and other browser features are unchanged. Windows playback still needs runtime verification.
