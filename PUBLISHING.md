# Velocity — publisher guide

## Publish from GitHub (Windows x64)

1. Keep this source in the public Velocity repository with GitHub Actions enabled. The workflow embeds that repository as the update channel. Keep the same repository, installer AppId and profile location.
2. For each release, increase the version in Cargo.toml, src/main.rs, ui/index.html and installer/Velocity.iss (or run SET-VERSION.ps1 with the new version). Update RELEASE-NOTES.md with the exact heading matching the version.
3. Open a pull request into main. The Windows workflow runs Rust tests and builds the installer without publishing anything. Review the changes and test the Windows artifact, including upgrading an existing profile.
4. Merge the reviewed release into main. GitHub Actions builds and tests again, then automatically publishes a stable GitHub release if its version is newer than the published releases. It uploads the installer as a draft, verifies the uploaded SHA-256 and size, and only then makes the release public. No manual tag or release upload is required. A repeat build of a published version never overwrites its release; bump the version for the next update.
5. If a workflow fails, inspect the Actions log. If it leaves a draft or a conflicting tag, review and resolve it before retrying. Do not reuse a published tag. The workflow can also be dispatched manually on main.
6. New users can download the initial installer at https://github.com/VelocityBrowser/Velocity-Browser/releases/latest/download/Velocity-Setup.exe. Existing compatible installations check the same stable release channel on launch and every 15 minutes while open. Settings → Update and recovery also permits manual checks.

The Evergreen WebView2 Runtime must already be installed (usually present on Windows 11; official download: https://developer.microsoft.com/microsoft-edge/webview2/). No Rust or C++ tools are required by end users. The installer registers the app with Windows and adds a Start menu shortcut. Optional desktop shortcut. Per-user install, no admin elevation requested.

## What users see

New stable release → background download (configurable in Settings → Update and recovery) → verified installer staged locally → release notes and Install update / Restart to update. Users choose when to close Velocity. Unsigned installers use the normal Windows installation prompts. For signed restart upgrades, compile with VELOCITY_UPDATE_SIGNER_SHA256 set to the trusted publisher certificate's SHA-256 fingerprint and Authenticode-sign the final installer with that certificate. The helper verifies both size/checksum and the trusted pinned certificate before silent installation. Do not enable this option until signing and upgrade tests pass. Older versions require a final manual upgrade to acquire the new updater. The installer preserves the local profile.

## Local build for the publisher

Install current Rust stable MSVC and Visual Studio C++ Build Tools, Inno Setup 6/7 and WebView2 Runtime. Run `BUILD-INSTALLER.bat` and enter the same actual `owner/repository` update channel. Alternatively in PowerShell: `./BUILD-INSTALLER.ps1 -Repository owner/repository`. The script tests, compiles and packages `dist/Velocity-Setup.exe`. Without a repository, the app works but update checks are disabled. `BUILD-WINDOWS.bat` still builds the standalone executable. The download channel is embedded at compile time, not editable by web content.

## Security and release checklist

- This source is not a compiled or code-signed installer. The GitHub pipeline must succeed before any actual installer exists. Windows SmartScreen may warn about unsigned builds. Do not ask users to ignore warnings. For public distribution, obtain Authenticode signing and sign both the executable before packaging and the final installer before publication; keep signing keys outside the repository and configure CI securely. This workflow does not sign files. Merging a new version into main is the publication approval; restrict who can merge into main and review each release before merging.
- GitHub release metadata over HTTPS is the trust source; the updater verifies the release asset SHA-256 digest and exact size, rejects unexpected repository paths, prereleases, older versions and missing digests, and only launches a verified installer after explicit user confirmation. A compromised publisher account can still distribute malicious updates; checksums alone are not publisher signatures. Protect GitHub with MFA and restrict tag/release rights. Do not publish sensitive browser builds before independent security review.
- Confirm fresh install, upgrade with existing bookmarks/settings, uninstall, new release notification, Later, manual check, checksum mismatch refusal, offline behavior, and actual download on Windows. Test with two real version tags and a dedicated test repo before publishing. WebView2 is a separate Microsoft runtime and updates independently.
