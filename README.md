# Velocity Browser

Velocity is an experimental Windows browser built in Rust using Microsoft WebView2, with tab management, local browser migration, memory-saving controls and in-app updates.

- [Download the latest release](https://github.com/VelocityBrowser/Velocity-Browser/releases/latest)
- [Proposed MIT licence](LICENSE)
- [Code signing policy](CODE-SIGNING.md) — SignPath approval is not yet granted.
- [Privacy notice](PRIVACY.md)
- [Build and release instructions](PUBLISHING.md)

Third-party components retain their respective licences. The experimental browser has not been security-audited.

---

# Velocity 0.2.13 — Red icon and faster release builds

The approved red V is embedded in the executable, taskbar and installer. GitHub Actions now caches Rust dependencies and uses the same optimized profile for tests and packaging. The first build populates the cache; later builds may be faster. See `UPDATE-TO-0.2.13.md` and `PUBLISHING.md`.

# Velocity 0.2.12 — Branding and browser import

See `RELEASE-NOTES.md` for changes and `PUBLISHING.md` for release steps. Settings → Import browser data copies bookmarks and recent history from a selected Chromium profile, and imports user-exported CSV passwords into the existing local Windows Credential Manager vault. No encrypted password database access or cookie migration.

# Velocity 0.2.11 — Windows installer and release updates

See [PUBLISHING.md](PUBLISHING.md) for the Windows installer and GitHub Releases workflow. This ZIP contains source and build scripts, not a compiled or signed installer. End users use the generated installer, not Rust.

---

# Velocity Browser 0.2.10 — Custom cursor light and settings tabs

- Settings > Appearance > Cursor light: enable/disable the effect and choose its diameter from 40 to 240 CSS pixels. Default is the previous 110 px glow. Preview updates while dragging; the final value is saved on release. The effect remains limited to Velocity’s own UI.
- Settings opens in a separate tab; subsequent requests focus the existing Settings tab. The previous website stays in its own tab. Settings tabs can be restored or reopened like other tabs.
- Existing profiles migrate automatically. Reset settings restores the default cursor light.
- Build with `BUILD-WINDOWS.bat`. Native Windows compilation has not been verified here.

---

# Velocity Browser 0.2.9 — Cursor light refinement

- Cursor glow reduced from 150 to 110 CSS pixels, with the center accent mix increased from 19% to 38% and inner falloff from 8% to 17%. The glow stays centered, follows the chosen theme and does not intercept input.
- No other functional changes. Build with `BUILD-WINDOWS.bat` as before. Native Windows compilation remains unverified.

---

# Velocity Browser 0.2.8 — Address bar and theme polish

- Space rejects inline URL completion and preserves typed search words. Clicking an existing address selects the whole URL; subsequent editing supports normal text selection.
- All static start-page wallpapers fill the available content area, while the search and Speed Dial remain centered.
- The local browser UI and start page have a subtle cursor light using the current theme accent. It does not alter the Windows system cursor or inject an effect into external websites. The effect updates on pointer movement only and does not intercept clicks.
- Install as before using `BUILD-WINDOWS.bat`. The Windows build and live WebView2 behavior have not been verified in this environment.

---

# Velocity Browser 0.2.7 — Settings and extension installer

## Install on Windows
Extract the whole ZIP to a new folder and run `BUILD-WINDOWS.bat`. Use the resulting `dist/Velocity.exe`. Requires current stable Rust, the MSVC C++ build tools and an up-to-date Microsoft Edge WebView2 Runtime. Existing local profile and settings are retained in `%LOCALAPPDATA%/VelocityBrowser`.

## Chrome extensions
1. Browse the Chrome Web Store and open a trusted extension listing. Ignore the store's **Download to Microsoft Edge** button: that is not a supported installation flow in embedded WebView2.
2. Copy the listing URL and open Velocity's puzzle menu → Manage extensions. The current store listing URL is filled in automatically when possible.
3. Paste the listing URL or the 32-character extension ID and click **Download for Velocity**. The separate Rust downloader requests a CRX3 package from Google's update service. It checks the developer signature and extension ID, then extracts files into a unique managed folder with archive size and path restrictions.
4. Review the manifest permissions and click Install this extension. WebView2 loads it as an unpacked extension. You can also import a signed local CRX3 file or select a trusted unpacked folder.

Limitations: this is an experimental alternative route, not native Chrome Web Store installation. Google may refuse some requests or return packages incompatible with WebView2. Developer-signature checking is not equivalent to Chrome's complete Web Store publisher-proof validation; manually imported CRX files can be self-signed by anyone. Install only trusted extensions. Automatic extension updates, full Chrome API coverage, action popups and extension options pages are not implemented. Keep managed folders intact while installed. Uninstall removes the native registration; extracted files may remain on disk.

## Settings and password vault
Open the main menu → Settings, Easy Setup → gear, or navigate to `velocity://settings`. The sidebar groups actual settings for appearance, performance, video, privacy, search, startup, downloads, accessibility, extensions and reset. Other categories explicitly describe unavailable features. Reset restores settings only, retaining bookmarks, history, logins and extensions.

Autofill and passwords includes opt-in native WebView2 autosave and form autofill settings. A separate manual vault saves passwords in Windows Credential Manager; only site, username and a random credential ID are kept in Velocity's state.json. Copy a password to the Windows clipboard or remove it via the vault. Clipboard history and other applications can access copied passwords. Manual vault entries do not automatically fill sites and are not linked to the native autosave store. There is no separate master-password/Windows Hello prompt, sync, password import/export or security audit. Use test credentials only until native behavior and security have been validated.

## Validation
JavaScript syntax, 16 existing logic checks, and the mocked extension/settings/vault UI tests passed. Native Windows compilation, Google's live download endpoint, CRX cryptographic verification execution, WebView2 extension installation, native autosave, and Credential Manager operations were not tested in the creation environment. Report build errors using `build.log`. This is source, not a compiled Windows executable.

---

# Historical release notes (older versions; limitations may be superseded above)

# 0.2.6 — Native extension preview (Windows)

- Click the puzzle icon, then Manage extensions, or enter `velocity://extensions`.
- Download an unpacked Manifest V3 extension from a trusted developer. Extract any ZIP manually. Choose the directory directly containing `manifest.json`; review permissions and confirm install. Keep that directory unchanged and in place: WebView2 uses unpacked files.
- Refresh, enable/disable, remove, or pin a management shortcut. Pinned shortcuts do not implement extension action popups.
- Chrome Web Store opens for browsing; direct Add to Chrome, CRX signature validation, automatic extension updates, full Chrome APIs, and extension popup/options hosting are not included. Do not install extensions from untrusted download services. The permission review lists declared manifest permissions, not an enforceable per-site policy. A full Chromium fork is not part of this release.
- WebView2 Runtime must be current; all website views use the same extensions-enabled profile. The separate trusted browser interface profile has extensions disabled. Close previous versions before starting this release. Installed extensions are managed by the WebView2 profile and survive restart.
- Smoke test: load `examples/velocity-extension-test` through the manager, visit https://example.com/ and verify the red badge. Disable the extension and reload; badge should disappear. Re-enable and reload, restart browser, then remove and reload. This is a manual Windows test, not a claim that it was run here.

# Velocity Browser — 0.2.1

A Windows-first, Opera GX-inspired browser prototype. Rust owns the window lifecycle, navigation, independent tab views, persistence and browser commands. The small local browser interface is HTML/CSS/JavaScript; it has no frontend dependencies or UI animations. Wry uses the installed Microsoft Edge WebView2 (Chromium) runtime to render actual websites. This is not a new all-Rust rendering engine or a complete Opera replacement.

## Build on Windows 10/11 (64-bit)

1. Install Rust from https://rustup.rs/ (stable MSVC toolchain, the default for Windows).
2. Install Visual Studio 2022 Build Tools from https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022 and select **Desktop development with C++**, including MSVC and Windows SDK. If rustup already installed these, skip this step.
3. Ensure the Evergreen WebView2 Runtime is installed: https://developer.microsoft.com/microsoft-edge/webview2/ (usually already installed).
4. Extract this entire ZIP to a folder. Double-click `BUILD-WINDOWS.bat`. The first build downloads dependencies and requires internet access. The output is `dist/Velocity.exe`. Run that file. You can also run `cargo run` from the project folder to see startup errors or `cargo test` to exercise URL parsing.

No installer or precompiled executable is included. A GitHub Actions workflow is included for building a Windows executable on GitHub if you choose to upload the source to your own repository.

## Features
- Opera GX-inspired dark shell and sidebar; four accent colours, no animations.
- Independent live tabs, instant local new-tab layout, no website renderer until navigation.
- Address/search bar, Google/DuckDuckGo/Bing, native website navigation and reload.
- Session restore (lazy), bookmarks, recent history, pinned tabs, reopen closed tabs (current session only), popup URLs routed into tabs (limited compatibility with OAuth/payment popups).
- Velocity Control with measured process-tree estimates, native suspension, request blocking and explicit unload of inactive tabs. Unloading loses in-memory page state, back/forward stack and ongoing work; the saved URL reloads when selected. It is not a CPU/RAM limiter.
- Speed dial, browser settings and native Windows window controls.
- Keyboard shortcuts in the browser toolbar/start page: Ctrl+T, Ctrl+W, Ctrl+Shift+T, Ctrl+L, Ctrl+R, Ctrl+H, Ctrl+D and Ctrl+Tab. Website-focused shortcuts are not globally intercepted; use the toolbar when on a website.

## Design notes
- Event-driven Rust UI loop (waits for events); a background worker samples process memory/CPU every five seconds. The browser shell never injects its privileged command handler into external websites. The shell uses a restrictive CSP, local HTML and a separate WebView2 profile. Website navigation is limited to HTTP(S) and about:blank. Browser metadata lives under `%LOCALAPPDATA%\VelocityBrowser`; the website profile retains normal site data. No app telemetry code is included; WebView2 and websites have their own network behaviours.
- Website speed depends on Chromium, the site, hardware and internet connection. No speed/RAM benchmark has been run. Keeping tabs warm trades RAM for faster switching. WebView2 uses its own renderer processes and may throttle background content.
- Experimental, unsigned, uncompiled in the creation environment. Windows integration (including z-order, focus, downloads, DPI, and website compatibility) must be tested. Not security-audited. Do not rely on it as your primary browser for sensitive activity yet. Extensions, sync, password manager, full download manager, private browsing, certificate UI, permissions UI, and Opera GX CPU/RAM limiters are not implemented. History clear only clears Velocity's own history list.
- If startup fails, run `RUN-DEV.bat` or inspect `%LOCALAPPDATA%\VelocityBrowser\startup-error.txt`.

## Source
`src/main.rs` Rust core; `ui/index.html` static browser shell; `Cargo.toml` dependencies and release optimisation; `BUILD-WINDOWS.bat` build helper.

## Version 0.1.2: blank window fix
The browser interface now loads from an embedded custom protocol instead of NavigateToString. No web server or external UI files are needed. If startup still fails, run OPEN-STARTUP-LOG.bat and provide the log. Your existing profile and settings are retained. Windows runtime testing is still required.

## Version 0.1.3: smart address bar and website motion reduction
- Address bar matches local bookmarks, browsing history and a small list of popular websites. Typing a matching prefix completes the URL inline. Use arrows and Enter to select a row, Tab to accept a selected URL, Escape to dismiss.
- With Google as the chosen search engine, online suggestions are enabled by default. Partial search text is sent to Google's unofficial suggestion endpoint over HTTPS after a 220 ms pause. URL-like input containing dots, slashes, email symbols and similar markers is excluded, but ordinary partial text may still contain private information. Turn off **Google search suggestions** in Settings to keep suggestions local. Bing and DuckDuckGo use local suggestions only. The network request is on one background Rust worker with a 2-second timeout and a small session cache; failures fall back to local results. Google may change or restrict the unofficial endpoint.
- In versions 0.1.3–0.2.1 the suggestion popup reserved temporary vertical space. Version 0.2.2 replaces that with a native overlay (see below).
- **Reduce website animations**, enabled by default and available in Settings or Performance, shortens CSS animation/transition durations, removes smooth CSS scrolling, and attempts to pause recognised YouTube thumbnail preview videos without touching the main player. It cannot remove every animation (canvas, JavaScript, embedded video, animated images, site-specific UI, etc.). Some websites may need motion to work properly; turn the setting off and reload if necessary. This is not an ad blocker and does not disable JavaScript or hardware acceleration.
- Tab UI and sidebar DOM updates are skipped when unchanged. The existing lazy tab loading, warm tab switching and manual tab unloading are preserved. Actual performance gains have not been benchmarked.
- New dependency: ureq (HTTPS autocomplete). The next build may download it automatically. No need to reinstall Rust or WebView2. The updated Windows executable has not been compiled or runtime-tested in the creation environment.


## Version 0.2.0 — Velocity Control
Open the speedometer icon in the toolbar or sidebar. Defaults for new settings: 512 MB soft memory target, 5 minutes inactive sleep, advertising and tracker filters on, background optimisation on, gaming mode on. Website motion reduction remains enabled by default (existing explicit settings are preserved). All switches are saved under the existing local profile.

- Memory target is **not a hard cap**. An estimated total resident memory above the target requests WebView2 low-memory mode for eligible inactive tabs immediately; background optimisation normally requests it after 30 seconds, and gaming mode also requests it immediately. A single active website or the engine's baseline can exceed 512 MB. No active renderer is killed. CPU percentage is normalized across logical CPUs. Process-tree totals can miss separately parented processes or double-count shared memory; the first CPU sample may be zero. Counts update every five seconds, not every frame.
- Automatic sleeping uses the native WebView2 TrySuspend/Resume API after the configured idle duration, not a forced reload. A page may decline suspension; retry is rate-limited. Pinned, loading, audible, known call/media sites, edited forms and recognised ongoing media are exempt where detectable. Detection is not exhaustive; pin important sessions. Sleeping may pause timers, notifications or connections; it does not guarantee RAM will be reclaimed. Manual unloading remains separate and destructive to in-memory state, with confirmation.
- The built-in blocker uses a small conservative list of advertising and analytics hostnames. WebView2 intercepts matching requests before normal network loading and returns a local blocked response. The UI counts successfully blocked requests per session. It is not EasyList/uBlock Origin, cannot guarantee removal of YouTube video ads or first-party trackers, and may miss worker/iframe requests. If a site breaks, disable the relevant filter and reload. No global proxy, altered certificates or DNS changes. Filter installation failures are logged and displayed. Rules are in src/control.rs.
- The active tab and pinned tabs are exempt from memory/sleep policy. Gaming mode is an aggressive browser memory hint, not an OS CPU priority adjustment or game FPS guarantee. Motion reduction remains separately configurable; it does not guarantee removal of all animations.
- Existing session/profile/history/bookmarks retained. New dependencies: sysinfo, webview2-com, windows. The latter two match the Wry Windows backend dependency versions. Cargo will download any missing crates at build time.
- Validation performed: JavaScript syntax and existing omnibox checks, plus sleep-guard tests. Windows build/runtime not tested here; Rust unit tests are included for filter rules and policy but have not been executed. Use `cargo test` after building on Windows. The `TEST-WINDOWS.bat` helper runs them. See `build.log` for a failed build and `OPEN-STARTUP-LOG.bat` for runtime errors.

## Version 0.2.1 — Opera-style main menu
Click the V logo in the top-left (or Alt+F in the browser interface). The menu opens instantly with grouped navigation, history and bookmark submenus, live tab search, page controls, zoom (50–200%, current tab), best-effort page text search, print, borderless window fullscreen, Settings, Velocity Control, About and Exit. New window, private window, downloads and extensions are explicitly disabled because the underlying features are not implemented.

- The menu is part of the existing trusted shell, with no new renderer, dependencies, animations, or periodic polling. In 0.2.1 it reserved a 340-logical-pixel strip while open. Version 0.2.2 replaces that mechanism with native clipping and layering. Close via the menu header, Escape, or clicking elsewhere in the shell.
- Ctrl+Space opens tab search, Ctrl+F opens page search, Alt+P opens Settings and F11 toggles borderless window fullscreen when the trusted interface has focus. These are not global shortcuts when a website has focus. Page search uses the Chromium window.find API and may not work on all page content, embedded frames or PDF viewers. Zoom is tracked in the current session, not saved across restarts.
- The existing profile, settings and Velocity Control implementation are unchanged. Existing explicit control preferences are preserved.
- Validation: 8 omnibox and 8 sleep-guard logic checks, script syntax checks, and Chromium menu interaction tests with a mocked Rust bridge passed. The native Windows build, page geometry, zoom, find and print require Windows runtime testing. No compiled executable is included.

## Version 0.2.2 — Velocity floating interface
- Main menu, address suggestions and tab context menus now report their exact visible rectangles to the Rust core. The Windows child window hosting the trusted shell is clipped to its toolbar, sidebar and popups, and raised above the website. All other page areas remain available for interaction. Website bounds depend only on the browser window size and sidebar preference, not whether any popup is open. No added webview, renderer or polling loop. If clipping fails, Velocity raises the website and records a message in startup.log.
- Graphite interface, custom geometric V logo, consistent menu icons, accent-aware highlight, improved context menus. Right-click a tab to duplicate, pin, or close; drag tabs within their pinned/unpinned section to reorder. Tab order is saved using the existing session file.
- Ctrl+J on a website opens WebView2's built-in download list. On the local start page, Downloads provides a button opening the Windows Downloads known folder. This is not a complete standalone download manager. Native keyboard accelerator handlers on website renderers route Ctrl+T/W/L/R/H/D/J/F/Space/Tab, Ctrl+Shift+T/Tab, Alt+F/P and F11 to the trusted shell. Other website keyboard input remains untouched.
- Existing 512 MB soft memory target, five-minute idle sleep, ad/tracker filters, gaming mode and saved settings remain unchanged.
- New window, private window, extensions, sync and advanced password management remain unimplemented. The Windows executable is not security-audited or benchmarked.
- Validation: 16 existing JavaScript logic checks, JavaScript syntax, Chromium mock-bridge UI integration (including popup rectangle reporting, drag/reorder, duplicate, download command, search, zoom and menu interactions). Native Rust/Windows compilation, HWND layering and focus, DPI scaling, native downloads and accelerators remain untested here. Run BUILD-WINDOWS.bat. If a build fails, send build.log; if startup or overlays fail, run OPEN-STARTUP-LOG.bat.

## 0.2.3 — Velocity Easy Setup
Click the top-right gear to open the floating setup panel. It uses the existing native overlay region and does not reserve webpage space. The gear inside the panel opens full settings. Themes, static backgrounds, start page preferences and Velocity Control options are saved in the Rust settings file. No VPN, AI integration, custom wallpaper import, browser sounds, shaders or full cookie/cache clearing are included. Memory is a soft target, not a hard cap.

### 0.2.4 — Ad blocking update
- EasyList/EasyPrivacy unconditional hostname rules downloaded on startup and every 24 hours, with local cached lists and bundled fallback. This is not a complete ABP filter engine: modifiers, exceptions, and general cosmetic rules are not imported.
- YouTube-specific cosmetic filtering and best-effort skip/acceleration when the player explicitly marks an ad. Toggle independently in Easy Setup; reload YouTube after changes. No promise of uninterrupted ad-free playback. Counters count blocked network requests, not accelerated videos.
- Native Windows build and live YouTube behavior require local testing. No general per-site exception UI yet.
