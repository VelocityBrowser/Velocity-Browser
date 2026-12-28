(() => {
  const defaults = { youtubeSkip: true, youtubeSpeed: true, twitchSpeed: true };
  let revision = 0;
  async function refresh() {
    const current = ++revision;
    const values = await chrome.storage.local.get(defaults);
    if (current !== revision) return;
    window.__velocityAds?.(values.youtubeSpeed === true, values.twitchSpeed === true, false, false, values.youtubeSkip === true);
  }
  chrome.storage.onChanged.addListener((changes, area) => {
    if (area === 'local' && Object.keys(defaults).some(key => key in changes)) refresh();
  });
  refresh();
})();
