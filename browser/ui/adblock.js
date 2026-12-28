(()=>{
 if(window.top!==window)return;
 const yt=/(^|\.)youtube\.com$/.test(location.hostname),tw=/(^|\.)twitch\.tv$/.test(location.hostname);
 if((!yt&&!tw)||window.__velocityAds)return;
 let accelerate=false,autoSkip=false,block=false,timer=null,interval=0,style=null,saved=null,waiting=false,lastSkip=null;
 const speeds=[15,8,4,2,1];
 const youtubeAds=['ytd-display-ad-renderer','ytd-promoted-sparkles-web-renderer','ytd-promoted-video-renderer','ytd-ad-slot-renderer','ytd-in-feed-ad-layout-renderer','ytd-banner-promo-renderer','ytd-action-companion-ad-renderer'];
 // Cosmetic blocking only for explicit ad placements, never the player or its ad markers.
 const twitchAds=['[data-a-target="display-ad"]','[data-test-selector="display-ad"]','[data-a-target="stream-display-ad"]','[data-a-target="sponsored-content"]'];
 const twitchMarker='[data-a-target="video-ad-label"],[data-test-selector="ad-banner-default-text"],[data-a-target="ad-countdown"],[data-test-selector="ad-countdown"],.player-ad-notice';
 function visible(node){return !!node&&!node.hidden&&node.getAttribute?.('aria-hidden')!=='true'&&!!node.getClientRects?.().length;}
 // Only activate a genuine enabled Skip Ad control inside the actual YouTube player.
 // The modern button may appear in a wrapper before the player sets its ad-showing class.
 const skipControls='button.ytp-skip-ad-button,button.ytp-ad-skip-button,button.ytp-ad-skip-button-modern,.ytp-skip-ad-button[role="button"],.ytp-ad-skip-button[role="button"],.ytp-ad-skip-button-modern[role="button"],.ytp-skip-ad-button button,.ytp-ad-skip-button button,.ytp-ad-skip-button-modern button,.ytp-ad-skip-button-container button,.ytp-ad-skip-button-slot button,.ytp-ad-skip-button-container [role="button"],.ytp-ad-skip-button-slot [role="button"],ytm-skip-ad-button button,ytm-skip-ad-button [role="button"]';
 function enabledSkip(node){
  if(!visible(node)||node.disabled||typeof node.click!=='function'||node.getAttribute?.('aria-disabled')==='true'||node.closest?.('[hidden],[inert],[aria-hidden="true"],[aria-disabled="true"],:disabled'))return false;
  const css=window.getComputedStyle?.(node);
  return !css||(css.display!=='none'&&css.visibility!=='hidden'&&css.visibility!=='collapse'&&css.pointerEvents!=='none'&&css.opacity!=='0');
 }
 function findSkip(player){
  if(!player)return null;
  return Array.from(player.querySelectorAll(skipControls)).find(enabledSkip)||null;
 }
 function restore(){if(!saved)return;const s=saved;saved=null;try{if(s.video.muted===true)s.video.muted=s.muted;if(s.forced!==null&&s.video.playbackRate===s.forced)s.video.playbackRate=s.rate;}catch{}}
 function rate(s,n){
  try{if(s.video.playbackRate!==n)s.video.playbackRate=n;s.forced=s.video.playbackRate;return Math.abs(s.forced-n)<0.01;}
  catch{return false;}
 }
 function accelerateAt(s){
  while(s.step<speeds.length-1){if(rate(s,speeds[s.step]))return;s.step++;}
  rate(s,s.rate);s.gaveUp=true;
 }
 function tick(){
  if(!accelerate&&!autoSkip)return;
  const player=yt?(document.querySelector('#movie_player')||document.querySelector('.html5-video-player')||document.querySelector('ytm-player')):document.querySelector('[data-a-target="video-player"]');
  const v=player?.querySelector('video');
  // Do not mask enforcement or change media while the service refuses playback.
  if(yt&&(v?.error||visible(document.querySelector('ytd-enforcement-message-view-model,yt-enforcement-message-view-model')))){restore();lastSkip=null;poll(750);return;}
  // Twitch can mount the ad countdown beside the video-player element.
  // Do not infer an ad from a generic banner, chat message, or video URL.
  const ad=yt?player?.classList.contains('ad-showing'):
   visible(player?.querySelector(twitchMarker))||visible(document.querySelector(twitchMarker))||
   Array.from(document.querySelectorAll?.(twitchMarker)||[]).some(visible);
  const now=Date.now();
  if(yt&&autoSkip){
   const skip=findSkip(player);
   if(skip){
    // A public Skip Ad button is sufficient evidence to click it, even if the
    // player hasn't marked the ad yet or temporarily has no video element.
    poll(150);
    restore();
    if(!lastSkip||lastSkip.node!==skip||now-lastSkip.at>=900){
     lastSkip={node:skip,at:now};
     try{skip.click();}catch{}
    }
    return;
   }
   lastSkip=null;
  }
  if(!player||!v||!ad){restore();lastSkip=null;poll(autoSkip?500:750);return;}
  poll(150);
  if(saved&&saved.video!==v){restore();lastSkip=null;}
  if(!accelerate){restore();return;}
  if(!saved)saved={video:v,muted:v.muted,rate:v.playbackRate,forced:null,lastTime:v.currentTime,lastProgress:now,gaveUp:false,step:0};
  const s=saved;
  if(!v.muted)v.muted=true;
  if(s.gaveUp)return;
  if(v.paused||v.seeking||v.readyState<2){
   if(s.forced!==null){rate(s,s.rate);}
   // Don't keep trying 15x when the live edge is unable to supply frames.
   if(v.paused||v.seeking)s.lastProgress=now;
   else if(now-s.lastProgress>1400){s.step++;s.lastProgress=now;if(s.step>=speeds.length-1)s.gaveUp=true;}
   return;
  }
  if(Math.abs(v.currentTime-s.lastTime)>0.04){s.lastTime=v.currentTime;s.lastProgress=now;}
  if(now-s.lastProgress>1400){s.step++;s.lastProgress=now;accelerateAt(s);return;}
  // Sites can reset playbackRate between segments; only enforce while marked as an ad.
  if(s.forced!==speeds[s.step]||v.playbackRate!==speeds[s.step])accelerateAt(s);
 }
 function poll(ms){if(timer!==null&&interval===ms)return;if(timer!==null)clearInterval(timer);interval=ms;timer=setInterval(tick,ms);}
 function sync(){
  if(!document.documentElement){
   if((accelerate||autoSkip||block)&&!waiting){waiting=true;document.addEventListener('DOMContentLoaded',()=>{waiting=false;sync();},{once:true});}
   return;
  }
  const selectors=yt?(block?youtubeAds:[]):(block?twitchAds:[]);
  if(selectors.length&&!style?.isConnected){style=document.createElement('style');style.textContent=selectors.join(',')+'{display:none!important}';(document.head||document.documentElement).append(style);}
  if(!selectors.length){style?.remove();style=null;}
  if((accelerate||autoSkip)&&timer===null){poll(autoSkip?500:750);tick();}
  if(!accelerate&&!autoSkip){if(timer!==null){clearInterval(timer);timer=null;}lastSkip=null;restore();}
 }
 function navigation(){restore();lastSkip=null;sync();tick();}
 window.__velocityAds=(youtube,twitch,twitchBlock=false,youtubeBlock=youtube,youtubeSkip=youtube)=>{
  accelerate=Boolean(yt?youtube:twitch);autoSkip=Boolean(yt&&youtubeSkip);if(!accelerate)restore();block=Boolean(yt?youtubeBlock:twitchBlock);sync();
 };
 document.addEventListener('visibilitychange',()=>{sync();tick();});window.addEventListener('pageshow',navigation);document.addEventListener('yt-navigate-finish',navigation);
})();
