# Velocity v0.1.10

- Added direct number-line inequality explanations and a drawn number-line preview for supported single-variable inequalities.
- Added opt-in local AI question analysis via Ollama and Gemma 3 (4B or 12B). Uses editable recognised question text or a user-selected screenshot, not automatic screen capture. No API key or cloud endpoint is configured by Velocity.
- AI output is marked as generated and may be wrong. A downloaded local model and running Ollama service are required. The native request runs off the UI thread with a single-job budget and timeout.
- No credentials or automatic answer submission. Screenshot selection is explicit; users should crop personal details. Windows and actual local model inference need testing.
