const defaults = { youtubeSkip: true, youtubeSpeed: true, twitchSpeed: true };
async function init() {
  const values = await chrome.storage.local.get(defaults);
  for (const key of Object.keys(defaults)) {
    const input = document.getElementById(key);
    input.checked = values[key] === true;
    input.onchange = async () => {
      try {
        await chrome.storage.local.set({ [key]: input.checked });
        document.getElementById('status').textContent = 'Saved';
      } catch {
        input.checked = !input.checked;
        document.getElementById('status').textContent = 'Could not save the setting.';
      }
    };
  }
}
init().catch(() => {document.getElementById('status').textContent = 'Could not load settings.';});
