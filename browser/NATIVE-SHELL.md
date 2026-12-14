# Native Velocity interface — experimental prototype

The production browser deliberately keeps its trusted UI and untrusted web content in separate WebView2 environments. Do not merge these profiles or expose privileged browser commands to websites.

The Windows-only example `examples/native_shell.rs` tests a different approach: native Win32 controls for tab selection, navigation, address entry and a local blank start screen, with WebView2 created lazily for website tabs only. It uses one separate experimental website profile per launch and has no access to the production profile or privileged UI IPC. The experiment is not included in the official executable or automatic updates. Do not use it for important browsing yet.

From the browser folder on Windows, with Rust MSVC and the WebView2 runtime:

```powershell
cargo run --release --example native_shell --features native-shell-prototype
```

To check it without launching:

```powershell
cargo check --example native_shell --features native-shell-prototype --target x86_64-pc-windows-msvc
```

The example's native controls are functional design scaffolding, not the final visual style. It intentionally lacks existing production settings, custom wallpaper, extensions, password management, fullscreen, detachable tabs, automatic updates, browser migration, bookmarks, downloads UI, accessibility and keyboard shortcut parity. Profile data for this experiment is stored under %LOCALAPPDATA%/VelocityNativePrototype; delete that experimental folder after closing the prototype to remove its data.

## Migration gates

1. Measure empty launch, one static website, ChatGPT, YouTube playback, and five inactive pages using private working set and resident working set separately. Record runtime version, OS, hardware, active tabs, time since launch and CPU at each checkpoint. Compare on the same computer and website workload, after 60 seconds settling. No RAM targets are guaranteed.
2. Port native tab strip, sidebar, address suggestions and browser shortcuts. Keep website rendering and user data in the existing isolated site context; never add a privileged website bridge.
3. Port native home page and themes, local image customisation, settings, bookmarks, history, downloads, extensions and password UI. Use existing validated Rust actions and explicit consent. Keep the current UI as a fallback until parity.
4. Preserve audio protection, fullscreen, window detachment, accessibility, high DPI, default-browser registration, profile recovery and updater/signing workflows. Test existing Windows installations and two successive automatic releases.
5. Compare measured private and resident memory, startup time, CPU and page responsiveness against the current version. Only replace the production shell after Windows testing demonstrates a meaningful benefit and all critical features work.

WebView2 remains required for website rendering even after the interface migration. Modern video and web applications cannot be made to consume a fixed memory amount without affecting their functionality.
