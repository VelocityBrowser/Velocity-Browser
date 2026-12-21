<p align="center">
  <img src="docs/velocity.png" alt="Velocity logo" width="88">
</p>

<h1 align="center">Velocity Browser</h1>

<p align="center">An independent, open-source browser for Windows.</p>

<p align="center">
  <a href="https://velocitybrowser.github.io/Velocity-Browser/"><strong>Official website</strong></a> &nbsp;·&nbsp;
  <a href="https://github.com/VelocityBrowser/Velocity-Browser/releases/latest/download/Velocity.exe"><strong>Download</strong></a> &nbsp;·&nbsp;
  <a href="https://github.com/VelocityBrowser/Velocity-Browser/releases/latest">Latest release</a>
</p>

## Download

**[Download Velocity for Windows](https://github.com/VelocityBrowser/Velocity-Browser/releases/latest/download/Velocity.exe)**

Download `Velocity.exe` and run it from a permanent, writable folder. No installer or extraction is required. Keep its original filename for automatic updates.

Requires Windows 10 or 11 (64-bit) and [Microsoft Edge WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

## Features

- Ultra Performance mode, memory monitoring and inactive-tab sleeping with audio playback protection.
- Website favicons, custom themes, local wallpapers and personalised Speed Dial images.
- Detachable tabs and website video fullscreen.
- Ad and tracker filtering, with configurable search suggestions.
- Browser data import and experimental Chromium extension support.
- Windows default-browser registration.
- Automatic in-app updates with a restart option.

## Releases

[View the latest published release](https://github.com/VelocityBrowser/Velocity-Browser/releases/latest) for downloads and changes. See [all releases](https://github.com/VelocityBrowser/Velocity-Browser/releases) for previous versions.

Existing compatible versions can update from within Velocity. The public version label is independent of the internal build tag, allowing updates from older releases.

## Project

[Build guide](browser/PUBLISHING.md) · [Native interface development](browser/NATIVE-SHELL.md) · [MIT licence](LICENSE) · [Privacy notice](PRIVACY.md) · [Code signing](CODE-SIGNING.md) · [Report an issue](https://github.com/VelocityBrowser/Velocity-Browser/issues)

Velocity is built in Rust using Microsoft WebView2 (Chromium). It is experimental and has not been security-audited. SignPath approval is pending; unsigned downloads may display Windows security warnings. Third-party components retain their own licences.

## Linux (experimental)

The Linux WebKitGTK preview targets 64-bit Ubuntu 24.04 with X11/XWayland. See [Linux build and installation instructions](browser/linux-package/README.md). Windows and Microsoft Store release workflows are unchanged. Download the Linux DEB from a successful Linux preview Actions run; this is not a stable Linux release yet.
