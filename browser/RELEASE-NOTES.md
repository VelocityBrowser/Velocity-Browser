# Velocity v0.1.8

- Maths page analysis now collects rendered question-page text, including offscreen scrollable content, before displaying a local summary of supported calculations. Includes an expandable recognised-text section.
- Improved Unicode mathematical digit and symbol normalization, superscripts, common fraction glyphs, semantic MathML, KaTeX and MathJax extraction, and SVG text labels.
- Multiple recognised questions can be displayed with individual working rather than rejecting the entire scan. Scans are bounded and run only while the panel is open.
- This is a local text and structured-maths analyser, not a vision AI or screenshot OCR engine. Canvas and image-only questions, unusual private-use font glyphs, and unsupported mathematical problems may remain unreadable. No automatic form submission or external AI upload.
