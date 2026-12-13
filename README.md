# Velocity Browser

**A lightweight, customisable, open-source web browser for Windows.**

Velocity is built in Rust and uses Microsoft Edge WebView2 (Chromium) to render websites. It focuses on giving users control over performance, appearance and their browsing experience.

[**Download Velocity for Windows**](https://github.com/VelocityBrowser/Velocity-Browser/releases/latest/download/Velocity.exe) · [Latest release](https://github.com/VelocityBrowser/Velocity-Browser/releases/latest) · [Report an issue](https://github.com/VelocityBrowser/Velocity-Browser/issues)

## Latest release

Visit the [latest release page](https://github.com/VelocityBrowser/Velocity-Browser/releases/latest) for the current published version, its download and release notes. See [release notes in the source repository](RELEASE-NOTES.md) for the most recent development changes.

## Features

- **Velocity Control** — memory targets, inactive-tab sleeping and background tab unloading.
- **Detachable tabs** — move website tabs into separate windows and return them to the main window.
- **Customisation** — themes, accent colours, cursor effects, Speed Dial and sidebar shortcuts.
- **Privacy controls** — ad and tracker filtering, with configurable search suggestions.
- **Browser migration** — import bookmarks and history from supported Chromium browsers, and passwords from a user-exported CSV.
- **Extensions** — experimental support for compatible Chromium extensions.
- **Default browser** — register Velocity for HTTP and HTTPS links in Windows Default apps.
- **Automatic updates** — background downloads and in-place updates, with a one-click restart option.

## Getting started

Velocity supports 64-bit Windows 10 and 11 with the [Microsoft Edge WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

Download `Velocity.exe`, move it to a permanent writable folder and open it. No setup wizard is required. Keep the filename `Velocity.exe` so automatic updates work. You can create a desktop shortcut yourself. Existing compatible installations can continue to update directly from the browser. Users of older installer-only updaters can obtain the transition build from [v0.2.22](https://github.com/VelocityBrowser/Velocity-Browser/releases/tag/v0.2.22).

Velocity is experimental and has not been security-audited. Current unsigned builds may display Windows publisher or security warnings.

## Project information

| Resource | Details |
| --- | --- |
| [MIT licence](LICENSE) | Open-source licence for Velocity's own code |
| [Privacy notice](PRIVACY.md) | Local data handling and network connections; draft for review |
| [Code signing policy](CODE-SIGNING.md) | SignPath application submitted; approval pending |
| [Build and release guide](PUBLISHING.md) | Build from source and publish Windows releases |
| [Release history](https://github.com/VelocityBrowser/Velocity-Browser/releases) | Previous releases and changes |
| [GitHub Actions](https://github.com/VelocityBrowser/Velocity-Browser/actions) | Automated builds and tests |

Contributions and feedback are welcome through GitHub issues and pull requests. Third-party components retain their respective licences.

---

**Velocity Browser** · Open source · Built for Windows
