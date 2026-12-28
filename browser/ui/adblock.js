(()=>{
 if(window.top!==window)return;
 const yt=/(^|\.)youtube\.com$/.test(location.hostname),tw=/(^|\.)twitch\.tv$/.test(location.hostname);
 if((!yt&&!tw)||window.__velocityAds)return;
 let accelerate=false,autoSkip=false,block=false,timer=null,interval=0,style=null,saved=null,waiting=false,lastSkip=null,skipState='waiting';
 const speeds=[15,8,4,2,1];
 const youtubeAds=['ytd-display-ad-renderer','ytd-promoted-sparkles-web-renderer','ytd-promoted-video-renderer','ytd-ad-slot-renderer','ytd-in-feed-ad-layout-renderer','ytd-banner-promo-renderer','ytd-action-companion-ad-renderer'];
 // Cosmetic blocking only for explicit ad placements, never the player or its ad markers.
 const twitchAds=['[data-a-target="display-ad"]','[data-test-selector="display-ad"]','[data-a-target="stream-display-ad"]','[data-a-target="sponsored-content"]'];
 const twitchMarker='[data-a-target="video-ad-label"],[data-test-selector="ad-banner-default-text"],[data-a-target="ad-countdown"],[data-test-selector="ad-countdown"],.player-ad-notice';
 function visible(node){return !!node&&!node.hidden&&node.getAttribute?.('aria-hidden')!=='true'&&!!node.getClientRects?.().length;}
 // Known player-specific classes plus an accessible-name fallback for layouts
 // that use different markup. Never press a generic page-level Skip link.
 const skipClass='.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern,ytm-skip-ad-button';
 const skipArea='.ytp-ad-skip-button-container,.ytp-ad-skip-button-slot,.ytp-ad-player-overlay-layout,.ytp-ad-player-overlay,.ytp-ad-module,ytm-skip-ad-button';
 const actionable='button,[role="button"],input[type="button"]';
 const candidates=skipClass+','+skipArea;
 function enabledSkip(node){
  if(!visible(node)||node.disabled||typeof node.click!=='function'||node.getAttribute?.('aria-disabled')==='true'||node.closest?.('[hidden],[inert],[aria-hidden="true"],[aria-disabled="true"],:disabled'))return false;
  const css=window.getComputedStyle?.(node);
  return !css||(css.display!=='none'&&css.visibility!=='hidden'&&css.visibility!=='collapse'&&css.pointerEvents!=='none'&&css.opacity!=='0');
 }
 function skipName(node,short=false){
  const labels=[node.getAttribute?.('aria-label'),node.getAttribute?.('title'),node.value,node.textContent];
  return labels.some(value=>{
   const name=String(value||'').trim().replace(/\s+/g,' ').toLowerCase();
   return /^(skip (this )?(ad|ads|advertisement|advertisements))$/.test(name)||(short&&name==='skip');
  });
 }
 function findSkip(player,ad){
  // Some layouts render the Skip button beside the video player, not inside it.
  // Exact, YouTube-specific classes are safe to look for across the document;
  // text-only fallback is restricted to player/ad-overlay controls.
  let seen=false;
  const known=new Set([...(player?.querySelectorAll(candidates)||[]),...(document.querySelectorAll(candidates)||[])]);
  for(const node of known){
   const exact=node.matches?.(skipClass);
   const children=Array.from(node.querySelectorAll?.(actionable)||[]);
   const buttons=children.length?children:node.matches?.(actionable)?[node]:[];
   if(buttons.length){
    for(const button of buttons){
     if(!exact&&!button.matches?.(skipClass)&&!skipName(button,true))continue;
     seen=seen||visible(button);if(enabledSkip(button))return {node:button,seen:true};
    }
   }else if(exact){
    // Older YouTube variants use a clickable div with the exact Skip Ad class.
    // Do not click a wrapper containing a disabled button.
    seen=seen||visible(node);if(enabledSkip(node))return {node,seen:true};
   }
  }
  if(player){
   for(const button of player.querySelectorAll(actionable)){
    if(!skipName(button,Boolean(ad||button.closest?.(skipArea))))continue;
    seen=seen||visible(button);if(enabledSkip(button))return {node:button,seen:true};
   }
  }
  return {node:null,seen:Boolean(seen)};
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
  if(yt&&(v?.error||visible(document.querySelector('ytd-enforcement-message-view-model,yt-enforcement-message-view-model')))){restore();lastSkip=null;skipState='blocked';poll(750);return;}
  // Twitch can mount the ad countdown beside the video-player element.
  // Do not infer an ad from a generic banner, chat message, or video URL.
  const ad=yt?player?.classList.contains('ad-showing'):
   visible(player?.querySelector(twitchMarker))||visible(document.querySelector(twitchMarker))||
   Array.from(document.querySelectorAll?.(twitchMarker)||[]).some(visible);
  const now=Date.now();
  if(yt&&!autoSkip)skipState='off';
  if(yt&&autoSkip){
   const found=findSkip(player,ad),skip=found.node;
   skipState=found.seen?'not_ready':'waiting';
   if(skip){
    // A public Skip Ad button is sufficient evidence to click it, even if the
    // player hasn't marked the ad yet or temporarily has no video element.
    poll(150);
    // Let the actual click handler run before restoring speed/mute, so a
    // playback-rate change cannot invalidate the control before activation.
    skipState='clicked';
    if(!lastSkip||lastSkip.node!==skip||now-lastSkip.at>=900){
     lastSkip={node:skip,at:now};
     try{skip.click();}catch{skipState='error';}
    }
    restore();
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
 function navigation(){restore();lastSkip=null;skipState='waiting';sync();tick();}
 window.__velocityAds=(youtube,twitch,twitchBlock=false,youtubeBlock=youtube,youtubeSkip=youtube)=>{
  const wasSkip=autoSkip,wasPolling=timer!==null;accelerate=Boolean(yt?youtube:twitch);autoSkip=Boolean(yt&&youtubeSkip);if(!accelerate)restore();block=Boolean(yt?youtubeBlock:twitchBlock);sync();if(autoSkip&&!wasSkip&&wasPolling)tick();if(!autoSkip)skipState='off';
 };
 window.__velocityAdsCheck=()=>{if(!autoSkip)return 'off';try{tick();return skipState;}catch{return 'error';}};
 document.addEventListener('visibilitychange',()=>{sync();tick();});window.addEventListener('pageshow',navigation);document.addEventListener('yt-navigate-finish',navigation);
})();
