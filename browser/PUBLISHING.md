# Velocity — publisher guide

## Publish from GitHub (Windows x64)

1. Use the public Velocity repository with GitHub Actions enabled. The workflow embeds its repository as the update channel; keep the same channel and profile location.
2. From the `browser/` folder, increase both version numbers using `./SET-VERSION.ps1 -Version 0.2.28` (example: next public version v0.1.1). Use `-PublicVersion` to explicitly choose a newer public label. Set the first line of RELEASE-NOTES.md to `# Velocity v<public version>`. The build uses Cargo.toml; the public version comes from PUBLIC-VERSION.
3. Open a pull request into main. The workflow runs Rust tests and builds the standalone executable without publishing it.
4. Review and test the build on Windows, then merge. GitHub Actions rebuilds, optionally submits the executable for SignPath signing when configured, and publishes a stable release containing only Velocity.exe. It checks the uploaded SHA-256 digest and file size before publishing the draft. Existing release assets are never overwritten.
5. If a workflow fails, inspect Actions. Resolve any incomplete draft or conflicting tag before retrying.
6. The official download URL is https://github.com/VelocityBrowser/Velocity-Browser/releases/latest/download/Velocity.exe.

## Public version and update compatibility

Starting with public v0.1 (internal build 0.2.27), the browser, website and GitHub release title use the public version. GitHub tags and the numeric executable file version retain the strictly increasing internal build for older clients, checksum validation, and downgrade protection. Do not reset Cargo.toml or retag/delete historical releases. Existing v0.2.26 clients can discover build v0.2.27 normally. Their first update prompt may still show the internal number; new clients display the public release label.

## Running and updating

The standalone executable requires the Microsoft Edge WebView2 Evergreen Runtime and 64-bit Windows 10 or 11. Place Velocity.exe in a permanent, user-writable NTFS folder before running it. No setup wizard or admin elevation is required. Create a shortcut manually if desired. Browser profile data stays in its existing local location, not alongside the executable.

Automatic updates check at startup and every 15 minutes, download and verify the new executable, then replace it on normal exit or via Restart to update. The update helper keeps Windows security checks and a recovery copy as before. Keep the filename Velocity.exe and close any other copies before updating. Users of installer-only updaters from before 0.2.16 must manually upgrade using an older transition release, such as v0.2.22, or download and run the new executable. Earlier releases retain their original assets. Previously installed copies still use their existing shortcuts and uninstall registration; standalone downloads do not create these automatically.

## Local build

Install current Rust stable MSVC and Visual Studio C++ Build Tools, plus WebView2 for running the browser. From the repository root, run `cd browser` in PowerShell, then `./BUILD-RELEASE.ps1 -Repository VelocityBrowser/Velocity-Browser`. It tests and builds dist/Velocity.exe. Without a repository, the app works but update checks are disabled. The old Inno Setup scripts are retained for historical/manual compatibility, not used for new official releases.

## Security and release checklist

- The experimental browser has not been security-audited. Unsigned downloads can trigger Windows warnings. Do not bypass those protections.
- SignPath signing is optional until approved and configured; see [CODE-SIGNING.md](../CODE-SIGNING.md). When enabled, verification failures block publication.
- HTTPS GitHub metadata supplies the update digest and size. A compromised publisher account can still distribute malicious updates. Keep MFA and reviewed release controls enabled.
- Test fresh standalone launch, existing installed-profile updates, normal exit and restart updates, checksum refusal and offline behavior. Test two successive real release versions. WebView2 updates independently.
