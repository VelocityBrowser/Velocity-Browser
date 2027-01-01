// The native host supplies both destinations. This code runs only for the
// canonical Lite player, never for an iframe embedded by an unrelated website.
(expected, watch) => {
  if (window.top !== window || location.href !== expected) return;
  let stopped = false;
  const observer = new MutationObserver(check);
  const timeout = setTimeout(stop, 30000);
  function stop() {
    stopped = true;
    observer.disconnect();
    clearTimeout(timeout);
    document.removeEventListener('playing', playing, true);
    window.removeEventListener('pagehide', stop);
  }
  function playing(event) {
    if (event.target.matches?.('#movie_player video')) stop();
  }
  function check() {
    if (stopped) return;
    if (location.href !== expected) return stop();
    const player = document.querySelector('#movie_player');
    const error = document.querySelector('#movie_player.ytp-error, .ytp-error-content-wrap, .ytp-error-content, yt-player-error-message-renderer');
    if (error && error.getClientRects().length && getComputedStyle(error).visibility === 'visible') {
      stop();
      location.replace(watch);
      return;
    }
    const v = player?.querySelector('video');
    if (v && !v.paused && v.readyState >= 3) stop();
  }
  document.addEventListener('playing', playing, true);
  window.addEventListener('pagehide', stop, {once:true});
  observer.observe(document.documentElement, {subtree:true,childList:true,attributes:true,attributeFilter:['class','hidden','style']});
  check();
}
