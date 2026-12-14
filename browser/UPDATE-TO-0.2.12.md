# Update VelocityBrowser/Velocity-Browser to v0.2.12

1. Leave your installed 0.2.11 in place for testing. Back up its profile while closed. Extract this ZIP and upload the source files to the same GitHub repository root. The existing `.github/workflows/windows.yml` is unchanged. Make sure `assets/`, `build.rs`, `src/browser_import.rs`, `Cargo.toml`, `ui/index.html`, `installer/Velocity.iss` and `RELEASE-NOTES.md` are present. Do not upload actual browser profile or password CSV files.
2. Commit to main, open Actions, and test the generated Velocity-Windows-Installer artifact on a separate Windows test environment if possible. The new native code has not yet been compiled in the authoring environment. The existing installer AppId and profile location are unchanged.
3. After a successful build, create the tag on that tested main commit using Git (from a local clone of the repository):
   ```sh
   git pull --ff-only origin main
   git tag v0.2.12
   git push origin v0.2.12
   ```
   Ensure you are on the main branch and at the exact tested commit. Do not create a release manually first: the tag workflow will create its draft.
4. In Actions check the tag workflow succeeds, then open Releases. Download the draft's exact Velocity-Setup.exe and test it. Publish the stable draft (mark latest). The installer filename must stay `Velocity-Setup.exe`.
5. Open your still-installed 0.2.11, Settings -> Update and recovery -> Check for updates. The embedded repository should be `VelocityBrowser/Velocity-Browser`. If it says no release channel, that copy must be replaced with a build configured for the repository. A published release must have a GitHub asset digest for updater verification. Choose a new installer filename on an NTFS drive, download, close Velocity, then run the installer manually. Verify the icon, About version, retained settings and bookmark/history import with test data first.

## Import browser data
Settings -> Import browser data. Select the browser, choose bookmarks and/or history, then select the source profile directory containing the files named `Bookmarks` and `History`. Close that browser before importing. The default folder is only a hint; find the exact profile path in the source browser's version/about page (e.g. chrome://version, opera://about). Other Chromium profiles can be selected manually. History is capped at 500 unique URLs including current entries; bookmarks are flattened and capped at 5000. Duplicates are skipped, source files are not modified. Passwords require a user-exported CSV with url, username and password columns. Imported HTTPS logins are saved to the manual vault via Windows Credential Manager, not native site autofill. Use test passwords first. Never upload a password export; it is plaintext. Delete it when finished. No cookies, active sessions, payment data, extensions or passkeys are imported.
