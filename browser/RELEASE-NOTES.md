# Velocity v0.1.25

- Completed downloads now display a checkmark and “Download complete”.
- Fixed downloads lingering at 100%: when WebView2 delays its completion notification, Velocity confirms the newly saved final file matches the reported transfer size, is stable, and is not still held open by a writer before updating the display.
- Native completion and interruption states remain authoritative. Partial files, old files, unknown download sizes and failed transfers are never marked complete by the fallback.
