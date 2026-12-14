# Velocity v0.1.2

## Performance
- Optional Ultra Performance mode releases eligible background renderers after 20 seconds. Audio, recent audio, pinned tabs, calls and edited pages remain protected on a best-effort basis. Never sleep overrides automatic unloading, including the YouTube saver.
- The manual unload button now checks page safety, live URL and navigation generation before releasing renderers.
- Release the hidden extension-management view when its work finishes. Installed extensions remain available; background extensions may stop when there are no website renderers.
- Sample known browser processes every five seconds and rediscover descendants every fifteen seconds. Send telemetry to the interface only when it is relevant.
- Report Windows private working set when available, or clearly labelled shared-inclusive resident working sets as a fallback. Display Velocity's own memory, descendant memory and total resident working sets separately.

## Native interface development
- Add an opt-in developer-only native Win32 shell prototype with native navigation, tab selection and lazy website rendering. The public executable retains the existing interface and isolated profiles. The native interface is not feature-complete and is not distributed in this release.

Existing profiles, wallpapers, tabs, bookmarks, audio playback protection, automatic updates and standalone download are retained. No sandbox or GPU protections are disabled. Memory targets are advisory; Windows build, live browsing, extension and performance benchmarks are required before claiming measured savings.

## Unreleased usability preview
Download tracking through native WebView2, sidebar shortcut editor and toggle, per-origin zoom persistence, native tab mute, local reading mode, and a 24 live-renderer admission budget with 4096 logical tabs. Download list records start/completion, not byte progress. Renderer cap is an admission guard, not an unlimited-tab guarantee. Manual Windows tests are required before release.
