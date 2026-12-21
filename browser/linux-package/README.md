# Velocity Browser — Linux preview

This experimental Linux build reuses Velocity's Rust core and HTML interface with
WebKitGTK 4.1 instead of Microsoft's Windows-only WebView2 engine. It does not
replace the existing Windows or Microsoft Store editions.

## First target

64-bit Ubuntu 24.04 and compatible newer Debian-based desktops with glibc 2.39
or newer, GTK 3 and WebKitGTK 4.1. An X11 display or XWayland is required. This
is not a pure Wayland build and does not require changing your desktop session.

Download the DEB artifact from a successful **Velocity Linux preview** Actions
run, unzip it, then from its folder install:

```sh
sudo apt install ./velocity-browser_*_amd64.deb
```

Launch **Velocity Browser** from the applications menu, or run
`velocity-browser` in a terminal. For now, newer Linux packages are installed
manually. Windows executables and Microsoft Store packages are never downloaded
as Linux updates.

## Scope of the preview

The shared interface, tabs, browsing, local profile, bookmarks, history, search,
settings and VelMods are intended to work. Linux file selection uses the desktop
portal. The Linux profile is independent of the Windows profile, under
`$XDG_DATA_HOME/velocity-browser` (or `~/.local/share/velocity-browser`).
Only one process can write to a profile at a time; close the current process
before launching a separate URL through the operating system.

WebKitGTK differs from Chromium: Chrome extensions, Windows Credential
Manager, Windows profile import, detached tabs, native WebView2 network
blocking, process suspension and native download pause/resume are not supported.
Some video formats, DRM or web applications may behave differently. Linux
downloads ask where to save the file and do not deliberately replace existing
files. Download progress is limited to start and completion for now.
Default browser integration is not yet automated; use your desktop settings.
Full native Wayland support and other architectures remain future work.

## Build from source

From the repository root:

```sh
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libx11-dev libxext-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev pkg-config
cd browser
cargo build --release --bin velocity-browser
./target/release/velocity-browser
```

Use the stable Rust toolchain. For desktop file picking, ensure a working
xdg-desktop-portal and the portal backend for your desktop. Keep system
WebKitGTK security updates installed. Don't disable its security sandbox.

The CI workflow compiles the app, runs native unit tests, and exercises the
browser on Xvfb with a local test page before producing the DEB. Hardware,
media, multiple desktop environments and all feature parity still require
real Linux testing.
