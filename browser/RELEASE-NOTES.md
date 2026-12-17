# Velocity v0.1.29

- Clicking Add to Chrome on an official Chrome Web Store listing now routes signed extension packages to Velocity’s installer rather than the generic Save As dialog. Review permissions and select Add extension to complete the installation.
- Prefer the actual Store package URL, with the verified download service as a fallback. Extension developer signature and requested ID must match.
- Restored the Extensions toolbar and browser menu buttons, with pinned compatible extensions visible again.
- Ordinary downloads are unchanged. Extensions that require unavailable WebView2 APIs may still be incompatible.
