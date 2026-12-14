(()=>{
 if(window.top!==window)return;
 const yt=/(^|\.)youtube\.com$/.test(location.hostname),tw=/(^|\.)twitch\.tv$/.test(location.hostname);
 if((!yt&&!tw)||window.__velocityAds)return;
 let enabled=false,timer=null,style=null,saved=null,waiting=false,lastSkip=null;
 const selectors=yt?['ytd-display-ad-renderer','ytd-promoted-sparkles-web-renderer','ytd-promoted-video-renderer','ytd-ad-slot-renderer','ytd-in-feed-ad-layout-renderer','ytd-banner-promo-renderer','ytd-action-companion-ad-renderer','.ytp-ad-overlay-container']:[];
 function restore(){if(!saved)return;const s=saved;saved=null;try{if(s.video.muted===true)s.video.muted=s.muted;if(s.forced!==null&&s.video.playbackRate===s.forced)s.video.playbackRate=s.rate;}catch{}}
 function rate(s,n){try{if(s.video.playbackRate!==n)s.video.playbackRate=n;s.forced=n;}catch{s.gaveUp=true;}}
 function tick(){
  if(!enabled)return;
  const player=yt?document.querySelector('#movie_player'):document.querySelector('[data-a-target="video-player"]');
  const v=player?.querySelector('video');
  const ad=yt?player?.classList.contains('ad-showing'):!!player?.querySelector('[data-a-target="video-ad-label"],[data-test-selector="ad-banner-default-text"]');
  if(!player||!v||!ad){restore();lastSkip=null;return;}
  if(saved&&saved.video!==v){restore();lastSkip=null;}
  const now=Date.now();
  if(!saved)saved={video:v,muted:v.muted,rate:v.playbackRate,forced:null,lastTime:v.currentTime,lastProgress:now,gaveUp:false,step:0};
  const s=saved;
  if(!v.muted)v.muted=true;
  if(yt){
   const skip=player.querySelector('.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-ad-skip-button-container button');
   if(skip&&!skip.disabled&&skip.getClientRects().length&&(!lastSkip||lastSkip.node!==skip||now-lastSkip.at>1200)){lastSkip={node:skip,at:now};skip.click();return;}
  }
  // Live Twitch streams frequently cannot be accelerated without buffering.
  // For YouTube start at 4x; back off on stalls instead of forcing 16x repeatedly.
  if(s.gaveUp)return;
  if(v.paused||v.seeking||v.readyState<2){
   if(s.forced!==null)rate(s,s.rate);s.lastProgress=now;return;
  }
  if(Math.abs(v.currentTime-s.lastTime)>0.04){s.lastTime=v.currentTime;s.lastProgress=now;}
  if(now-s.lastProgress>1300){
   if(s.step===0){s.step=1;s.lastProgress=now;rate(s,yt?2:1);if(tw)s.gaveUp=true;}
   else{rate(s,s.rate);s.gaveUp=true;}
   return;
  }
  const desired=s.step===0?(yt?4:1.5):2;
  if(s.forced===null||s.forced!==desired)rate(s,desired);
 }
 function start(){
  if(!enabled)return;
  if(!document.documentElement){if(!waiting){waiting=true;document.addEventListener('DOMContentLoaded',()=>{waiting=false;start();},{once:true});}return;}
  if(selectors.length&&!style?.isConnected){style=document.createElement('style');style.textContent=selectors.join(',')+'{display:none!important}';(document.head||document.documentElement).append(style);}
  if(timer===null){timer=setInterval(tick,220);tick();}
 }
 function navigation(){if(!enabled)return;restore();lastSkip=null;start();tick();}
 window.__velocityAds=(youtube,twitch)=>{const on=Boolean(yt?youtube:twitch);if(on===enabled){if(on)start();return;}enabled=on;if(on){start();return;}if(timer!==null){clearInterval(timer);timer=null;}style?.remove();style=null;lastSkip=null;restore();};
 document.addEventListener('visibilitychange',()=>{if(enabled){start();tick();}});window.addEventListener('pageshow',navigation);document.addEventListener('yt-navigate-finish',navigation);
})();