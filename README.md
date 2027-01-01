<p align="center">
  <img src="docs/velocity.png" alt="Velocity logo" width="88">
</p>

<h1 align="center">Velocity Browser</h1>

<p align="center">An independent, open-source browser for Windows.</p>
<p align="center">Founded by <strong>Harrison John Dickinson</strong>.</p>

<p align="center">
  <a href="https://velocitybrowser.uk/"><strong>Official website</strong></a> &nbsp;·&nbsp;
  <a href="https://apps.microsoft.com/detail/9PKZ5DK1JN42"><strong>Download from Microsoft Store</strong></a> &nbsp;·&nbsp;
  <a href="https://github.com/VelocityBrowser/Velocity-Browser/releases/latest">Latest release</a>
</p>

## Download

**[Download Velocity from Microsoft Store (recommended)](https://apps.microsoft.com/detail/9PKZ5DK1JN42)**

Install through Microsoft Store for Microsoft-signed packaging and Store-managed updates. The Store version may differ from the latest GitHub release.

[Download the portable EXE from GitHub](https://github.com/VelocityBrowser/Velocity-Browser/releases/latest/download/Velocity.exe) if you prefer a standalone version. Run it from a permanent, writable folder. Keep the original filename for compatible in-app updates. Standalone downloads are unsigned and may trigger SmartScreen warnings.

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

Velocity is built in Rust using Microsoft WebView2 (Chromium). It is experimental and has not been security-audited. Public code signing is not yet available for standalone releases; unsigned downloads may display Windows security warnings. Third-party components retain their own licences.
