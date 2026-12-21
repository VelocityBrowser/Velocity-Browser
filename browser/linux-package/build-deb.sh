#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
test "$(uname -m)" = x86_64
version="$(sed -nE 's/^version = "([0-9]+\.[0-9]+\.[0-9]+)"$/\1/p' Cargo.toml | head -1)"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
install -Dm755 target/release/velocity-browser "$stage/usr/bin/velocity-browser"
install -Dm644 assets/velocity.png "$stage/usr/share/pixmaps/velocity-browser.png"
install -Dm644 linux-package/velocity-browser.desktop "$stage/usr/share/applications/velocity-browser.desktop"
install -Dm644 linux-package/README.md "$stage/usr/share/doc/velocity-browser/README.md"
mkdir -p "$stage/DEBIAN" dist/linux
cat > "$stage/DEBIAN/control" <<EOF
Package: velocity-browser
Version: ${version}~linuxpreview1
Section: web
Priority: optional
Architecture: amd64
Maintainer: Velocity Browser
Depends: libc6 (>= 2.39), libgcc-s1, libgtk-3-0t64 | libgtk-3-0, libwebkit2gtk-4.1-0, libx11-6, libxext6, libxkbcommon0, libxkbcommon-x11-0, xdg-utils
Recommends: xdg-desktop-portal, gstreamer1.0-plugins-good, gstreamer1.0-libav
Description: Velocity Browser Linux preview
 Experimental native Linux build using WebKitGTK with X11 or XWayland.
EOF
package="velocity-browser_${version}~linuxpreview1_amd64.deb"
dpkg-deb --root-owner-group --build "$stage" "dist/linux/$package"
dpkg-deb --info "dist/linux/$package"
(cd dist/linux && sha256sum "$package" > SHA256SUMS)
