// Invoked once on a user switch or an existing idle check. No page IPC or timer.
// Only a bounded integer can authorise an automatic unload.
automatic => {
  if (automatic && (!document.hidden || window.__velocityCanSleep?.() !== true)) return -1;
  const root = document.querySelector('#movie_player');
  const video = root?.querySelector('video.html5-main-video, video.video-stream');
  if (!video) {
    // Keep the existing policy for non-player YouTube pages.
    return automatic && location.pathname !== '/watch' && !location.pathname.startsWith('/embed/') ? 0 : -1;
  }
  if (root.matches('.ad-showing, .ad-interrupting, .ytp-live, .ytp-error') ||
      video.srcObject || video.seeking || video.ended || video.readyState < 1 ||
      !Number.isFinite(video.duration) || video.duration <= 0 ||
      !Number.isFinite(video.currentTime) || video.currentTime < 0 ||
      video.currentTime >= video.duration || (automatic && !video.paused)) return -1;
  if (video.currentTime === 0 && video.played?.length === 0 &&
      /[?&](?:start|t|time_continue)=/.test(location.search)) return -1;
  return Math.floor(video.currentTime);
}
