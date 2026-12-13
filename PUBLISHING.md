# Velocity — publisher guide

## First public release (Windows x64)

1. Create a public GitHub repository (for example `velocity-browser`) under your own account. A public repository is required for unauthenticated update checks. Do not upload your browser profile, credentials, build logs or personal files. This ZIP contains source only.
2. Extract this ZIP. Upload its contents to the root of that repository, including the hidden `.github` directory. Use GitHub Desktop, Git or GitHub's upload interface (verify that `.github/workflows/windows.yml` appears). Commit to `main`. In repository Settings → Actions, allow the workflow to run. No personal token is needed for the build; the release job requests the repository token's contents-write permission.
3. Open Actions → Velocity Windows installer. A push to main or manual dispatch produces a downloadable `Velocity-Windows-Installer` artifact containing `Velocity-Setup.exe`. The executable contains the actual repository name as its fixed update channel. Wait for the green build result; if it fails, inspect the log rather than publishing.
4. Test the installer on a Windows 10/11 x64 PC. The Evergreen WebView2 Runtime must already be installed (usually present on Windows 11; official download: https://developer.microsoft.com/microsoft-edge/webview2/). No Rust or C++ tools are required by end users. The installer registers the app with Windows and adds a Start menu shortcut. Optional desktop shortcut. Per-user install, no admin elevation requested.
5. Create and push tag `v0.2.14` on the tested source commit. For example, using Git in your local clone:
   ```sh
   git tag v0.2.14
   git push origin v0.2.14
   ```
6. The tag workflow tests and builds again, then creates a **draft** GitHub release with the installer and `RELEASE-NOTES.md`. Download and test that exact installer. In GitHub → Releases, edit the draft, confirm the notes and installer, and click Publish release (stable, not prerelease; mark latest). Do not change the repository name after distribution.
7. Share `https://github.com/YOUR-ACCOUNT/YOUR-REPOSITORY/releases/latest/download/Velocity-Setup.exe` on your website or Discord (substitute your real names). The URL always points to the published latest release's installer. The release page itself lists notes and downloads.

## Publish future versions

Keep the same repository, installer AppId and profile location. Commit new source; increment `Cargo.toml` version, update version labels in `src/main.rs`, `ui/index.html` and `installer/Velocity.iss` (or use `SET-VERSION.ps1 -Version 0.2.14`). Replace `RELEASE-NOTES.md` with that version's changes, with exact first line `# Velocity 0.2.14`. Commit and push main, test its artifact, then push `v0.2.14`. Publish its draft after testing. Do not reuse tags or overwrite a published version. All already-installed builds pointing to that same repository check on startup and about every 6 hours while running. Settings → Update and recovery permits manual checking.

## What users see

New stable release → background download (configurable in Settings → Update and recovery) → verified installer staged locally → release notes and Install update / Restart to update. Users choose when to close Velocity. Unsigned installers use the normal Windows installation prompts. For signed restart upgrades, compile with VELOCITY_UPDATE_SIGNER_SHA256 set to the trusted publisher certificate's SHA-256 fingerprint and Authenticode-sign the final installer with that certificate. The helper verifies both size/checksum and the trusted pinned certificate before silent installation. Do not enable this option until signing and upgrade tests pass. Older versions require a final manual upgrade to acquire the new updater. The installer preserves the local profile.

## Local build for the publisher

Install current Rust stable MSVC and Visual Studio C++ Build Tools, Inno Setup 6/7 and WebView2 Runtime. Run `BUILD-INSTALLER.bat` and enter the same actual `owner/repository` update channel. Alternatively in PowerShell: `./BUILD-INSTALLER.ps1 -Repository owner/repository`. The script tests, compiles and packages `dist/Velocity-Setup.exe`. Without a repository, the app works but update checks are disabled. `BUILD-WINDOWS.bat` still builds the standalone executable. The download channel is embedded at compile time, not editable by web content.

## Security and release checklist

- This source is not a compiled or code-signed installer. The GitHub pipeline must succeed before any actual installer exists. Windows SmartScreen may warn about unsigned builds. Do not ask users to ignore warnings. For public distribution, obtain Authenticode signing and sign both the executable before packaging and the final installer before publication; keep signing keys outside the repository and configure CI securely. This workflow does not sign files.
- GitHub release metadata over HTTPS is the trust source; the updater verifies the release asset SHA-256 digest and exact size, rejects unexpected repository paths, prereleases, older versions and missing digests, and only launches a verified installer after explicit user confirmation. A compromised publisher account can still distribute malicious updates; checksums alone are not publisher signatures. Protect GitHub with MFA and restrict tag/release rights. Do not publish sensitive browser builds before independent security review.
- Confirm fresh install, upgrade with existing bookmarks/settings, uninstall, new release notification, Later, manual check, checksum mismatch refusal, offline behavior, and actual download on Windows. Test with two real version tags and a dedicated test repo before publishing. WebView2 is a separate Microsoft runtime and updates independently.
