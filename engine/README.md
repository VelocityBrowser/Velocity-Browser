# Velocity Engine — Experimental 0.1.0

A separate Windows browser based on Servo v0.9.0, built from pinned upstream source with Velocity's native Rust/egui chrome customisations. This is a starting point for an independently maintained Servo-based engine, not a new web engine written from scratch.

- No WebView2, Chromium or privileged HTML interface is used by this experiment.
- Servo provides HTML/CSS/JavaScript rendering, GPU compositing, native tabs/navigation, networking and its existing media support.
- Velocity adds a dark crimson native theme, window branding, executable icon and a separate experimental Windows configuration directory.
- The default homepage is blank. The existing production browser, profile, updater, website and code-signing workflow are not modified.

## Build and test on Windows

Install Git, 64-bit Rust MSVC, Python, uv, and the Visual Studio C++ tools with the Windows SDK and ATL components. Follow [Servo's Windows build prerequisites](https://book.servo.org/building/windows.html). Servo's build tools handle its additional dependencies, including media libraries. A first build is large and may require substantial disk space and memory.

From the root of this experimental branch:

```powershell
powershell -NoProfile -File .\engine\BUILD-ENGINE.ps1
```

To prepare and validate source without compiling, add `-PrepareOnly`. The script refuses to overwrite unrelated local modifications or change the pinned revision. If a checkout is incomplete, use a new `-WorkDirectory`.

The expected result is `engine/dist/Velocity-Engine-Experimental-Windows-x64.zip`. Extract the entire archive into a new folder and run the included ServoShell executable (currently still named servoshell.exe). Keep its DLLs and resources together. This is not a single-file production release.

A separate GitHub Actions workflow builds the same experimental package as a workflow artifact. No stable release is published and no stable updater is pointed to it.

## Test checklist

| Scenario | Acceptance gate |
| --- | --- |
| Start and navigate | Window displays Velocity branding, renders example.com and supports back/forward and tabs |
| Engine isolation | No WebView2 child processes; existing Velocity profile remains unchanged |
| Google / ChatGPT / Discord | Record rendering, sign-in and interaction failures; do not assume compatibility |
| YouTube | Record video decoding, audio, fullscreen and background playback |
| Resource use | Compare private working set, total working set, CPU and GPU on identical workloads after 60 seconds |
| Security | Review upstream sandbox status and permission handling; do not use sensitive accounts in the preview |

The prototype does not yet contain Velocity Control, tab-sleep policy, custom Speed Dial, password manager, browser migration, extensions, automatic updates or full UI parity. Some modern sites, DRM and media codecs may fail. Servo itself is experimental. Do not make this your default browser or use it for sensitive accounts.

## Development path

1. Build the pinned baseline and verify native chrome and clean profile separation.
2. Implement a backend-independent Velocity tab and navigation model using Servo APIs rather than WebView2-specific calls.
3. Port themes, start page, bookmarks, history, permissions and media-aware resource policy. Never disable site isolation or certificate verification to reduce memory.
4. Test website compatibility and comparable performance. Use measurements before claiming savings.
5. Audit packaging, security, upstream update policy and signing before any stable migration.

## Licensing and attribution

Servo and its dependencies retain their original licenses, including MPL-2.0 for covered Servo files. The preparation script modifies the upstream files in place while preserving license headers. The Velocity repository's MIT license does not replace upstream licenses. Any redistribution must retain upstream notices and provide the corresponding modified source and build instructions. The exact upstream revision and modification script are committed here.

Upstream: https://github.com/servo/servo/tree/v0.9.0
