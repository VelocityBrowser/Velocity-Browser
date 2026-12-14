# Velocity v0.1.6

- Replaced the manual maths calculator with a local page-aware maths solver on supported Sparx Maths sites. It scans visible question text while opened, shows the detected question and answer with working, and can scan selected text.
- Supports arithmetic, fractions expressed as divisions, powers, percentages, and simple linear equations of the form ax+b=c. Unsupported or ambiguous questions do not produce guessed answers. Does not submit answers or access account credentials.
- Removed the separate Sparx Maths sidebar preset and existing saved Sparx shortcut entries; the solver remains a sidebar tool.
- Live authenticated Sparx page layout has not been verified. Diagrams, canvas-rendered questions, complex algebra, and general word problems are not supported.
