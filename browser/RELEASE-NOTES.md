# Velocity v0.1.11

- Added opt-in automatic maths question analysis with a start/stop control. Built-in supported answers are produced first; unfamiliar questions use local Gemma AI with an in-memory WebView2 screenshot and recognised text, without choosing a file each time.
- Added automatic question fingerprinting, stale-result rejection, bounded inference, retry feedback and a two-minute local model keep-alive.
- Optional numeric answer filling only for one explicitly labelled empty input on the same recognised question. Never overwrites an existing answer, clicks submit/next, enters credentials or attempts custom drawing widgets.
- Screenshot capture covers the active WebView viewport; rendered text analysis covers the question page. AI requires Ollama and a downloaded Gemma 3 model. Model answers can be incorrect, and unchanged canvas-only diagrams may require Retry. No cloud endpoint is configured by Velocity.
- Windows compilation, actual model inference and live authenticated site controls require verification before claiming reliable operation.
