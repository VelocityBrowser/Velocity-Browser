# Velocity 0.2.13

## Improvements
- New red V application, taskbar and installer icon.
- GitHub Actions reuses cached Rust dependency artifacts between builds.
- Installer tests and compilation share the release profile; tests remain required.
- No change to browser runtime optimisation or update channel.

## Also included from 0.2.12
- Cleaner top-right VELOCITY label, without the permanent version number.
- Bookmark and recent history import from compatible Chromium browser profiles.
- Manual password CSV import into Windows Credential Manager; no automatic autofill of imported passwords.

## Notes
- Windows build and cache timing must be verified in CI. Cookies, sessions, passkeys and extensions are not migrated. The installer remains unsigned unless the publisher configures signing.
