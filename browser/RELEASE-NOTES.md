# Velocity v0.1.15

- Faster startup path: display the browser interface before restoring the active website and defer nonessential maintenance until after startup.
- Detect other browser profiles in the background instead of blocking launch or opening import settings.
- Delay initial resource sampling, update checking and pinned extension enumeration; prevent repeated startup work from duplicate ready messages.
- Keep cached and built-in request filtering enabled, while delaying the initial online filter-list refresh.
- Add elapsed-time startup diagnostics to help measure launch performance on Windows. Actual speed gains depend on the device and WebView2 runtime.
