# Velocity Native Engine — 0.0.5

Independent, original browser engine prototype. This branch starts from the stable repository but the native-engine executable does not load or link Servo, Chromium, WebView2, Gecko or WebKit. It uses egui for native windowing/text drawing and reqwest/rustls for HTTP/TLS; these are general-purpose libraries, not web engines.

## Implemented
- Original HTML tokenizer/tree builder with basic attributes, entities and raw text handling.
- Original CSS parser, simple tag/class/id/descendant selectors, specificity, inline declarations and inherited colour/font size.
- Original block and inline word layout, wrapping, margins/padding, background painting and link hit testing.
- Native browser chrome, tabs, back/forward, home, reload, HTTP/HTTPS and redirects, basic error handling.
- Separate built-in demo page with CSS and real links. Bounded response and parser sizes, verified TLS, no page script execution.

- Same-origin external CSS in document order, bounded PNG/JPEG/WebP/GIF-first-frame/static SVG decoding, image layout and texture caching.
- Simplified equal-column grid and flex row/column layout, gaps, percentage widths, maximum widths, line height and rounded block backgrounds. Not standards-complete.
- Crimson browser chrome, original project icon, dark new-tab page and native search box. Page layout is cached until width or document changes.

## Not implemented
Full HTML5 parsing, full CSS flex/grid algorithms, cross-origin resources, inline SVG, JavaScript, DOM scripting, forms, cookies, storage, media, accessibility tree, multiprocess sandbox, full standards compliance, production security audit. Many websites will render poorly or not at all. This is not a replacement for the stable browser. Do not use it for sensitive accounts.

## Build
Install stable Rust (MSVC on Windows) and Visual Studio C++ build tools.
From the repository root:
```powershell
cargo test --manifest-path native-engine/Cargo.toml
cargo build --release --manifest-path native-engine/Cargo.toml
.\native-engine\target\release\velocity-engine.exe
```
The branch-specific Windows workflow runs tests, builds the executable and uploads it as an artifact. It does not publish a stable release or modify the stable updater.

## Next milestones
1. HTML5 parsing recovery, CSS media queries, cross-origin resource policy, advanced layout and typography.
2. Flex/grid, form controls, accessibility and navigation policy.
3. A scripting runtime and DOM bindings (or an independently written ECMAScript interpreter if desired), with process isolation and security design.
4. Media, web platform APIs, conformance tests, fuzzing and security review.

### Layout correction
Viewport-based width/height, basic auto horizontal centring, HTML/body background propagation, common omitted end-tag recovery and basic :link selectors. Includes a local regression fixture, not a site-specific rendering override.

### 0.0.3 site compatibility pass
Basic table row/cell sizing, legacy width/height/bgcolor, child selectors, noninteractive form placeholders and selected-option rendering, CSS link decoration, bounded unsized image fallback and detailed network errors. The CERN shortcut explicitly uses HTTP; HTTPS verification remains enabled. Table alignment across rows, form submission, cross-origin resources and full CSS layout remain incomplete.

### 0.0.4 layout pass
Nested CSS media rules (basic screen width/height/orientation queries), improved compact table cells, some intrinsic flex sizing, percent maximum widths, CSS font percentages and list marker handling, aspect-ratio-preserving image scaling and a temporary viewport-relative cap for oversized images. HTTP compressed responses enabled. Cross-origin assets and full interactive forms remain unsupported. The image height cap is a preview safeguard, not standards-compliant replaced-element layout.

### 0.0.5 CSS cascade and overflow pass
Relative font sizes are computed against the parent rather than repeatedly multiplying from competing rules; important declarations and simple inherited CSS variables are supported. Simple attribute selectors, visibility, compact flex allocation and long-word wrapping are improved. Absolute/fixed positioned content is temporarily omitted from normal flow (including visible overlays); this is a deliberate readable-preview compromise, not CSS positioning support. Forms remain visual only. Same-origin resource policy unchanged.
