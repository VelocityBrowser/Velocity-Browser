# Velocity Chromium Lab

Isolated Windows x64 browser experiment using Electron 45.8.2 with bundled Chromium.
Stable Velocity, the WebView2 installation and the Microsoft Store package are unaffected.
The code customises the browser around unmodified Chromium binaries. It does not
compile or patch Chromium itself.

## Open and compare

Unzip the full build and run **Velocity Chromium Lab.exe** from its folder.
The title bar should show CHROMIUM LAB. No installation, administrator privileges,
profile import or default-browser change is needed. This is a test browser for
non-sensitive sites. Use the regular browser for accounts and passwords.

* Type an address or search with Brave. Ctrl+T, Ctrl+W, Ctrl+L, Ctrl+Tab, Ctrl+Shift+Tab
  and Ctrl+R work. Right-click a tab to pin it, or a link to open it in a new tab.
* Switch between 14 Velocity frame themes next to the address field. Preferences,
  browsing sessions and site storage are temporary. The app keeps its own
  Electron runtime data under %APPDATA%\VelocityChromiumLab.
* The settings button controls basic ad/tracker filtering and optional Memory saver.
  After one minute away, the latter may unload a quiet page. Selecting it reloads
  the URL without restoring history, scripts, scroll or unsaved page state. Keep
  it off while editing. Calls, media, forms, typing and pinned tabs have extra guards.
* The bundled video helper is experimental. The domain filter uses the built-in
  Velocity lists only. There is no password vault, extension manager, CAD, sync,
  auto-updater, DRM integration, permission granting, pop-up support or download manager.
  Don't use this snapshot indefinitely. The pinned runtime needs maintenance.

For a fair comparison use the same PC, sites, extensions off, the same playback
state and one browser at a time. Record start-to-ready time, CPU and total memory
after loading the same four sites and again after 90 seconds on a new tab.
Repeat three times, then compare medians and tab wake behaviour. Use the same
Windows measurement in both runs and include child processes. Lab's start page
sums process working sets (shared pages can be counted twice), so avoid comparing
that number directly to native Velocity's private-memory counter. No speedup is assumed.

## Build

From this directory in the checkout, use Node 24 and PowerShell on Windows to run
'./build.ps1 -SmokeTest'. It generates the shared UI assets, runs policy tests,
verifies the pinned x64 Electron archive with its upstream release SHA-256,
and checks a loopback page before packaging. Runtime licences stay in the output.
The browser app has no npm dependencies. For a pre-generated source bundle use
'./build.ps1' in its own folder. The output is a separate out directory.
