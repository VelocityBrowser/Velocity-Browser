(()=>{
 const host=location.hostname,embedded=window.top!==window;
 const yt=/(^|\.)youtube\.com$/.test(host)||/^(www\.)?youtube-nocookie\.com$/.test(host);
 const tw=/(^|\.)twitch\.tv$/.test(host),netflix=host==='www.netflix.com'||host==='netflix.com';
 if(embedded&&!(yt&&location.pathname?.startsWith('/embed/')))return;
 if((!yt&&!tw&&!netflix)||window.__velocityAds)return;
 let accelerate=false,autoSkip=false,block=false,timer=null,interval=0,style=null,saved=null,waiting=false,skipState='waiting',playerObserver=null,observedPlayer=null;
 const speeds=[15,8,4,2,1];
 let contentSrc='',probe=null,attempt=null,breakSrc='';
 const youtubeAds=['ytd-display-ad-renderer','ytd-promoted-sparkles-web-renderer','ytd-promoted-video-renderer','ytd-ad-slot-renderer','ytd-in-feed-ad-layout-renderer','ytd-banner-promo-renderer','ytd-action-companion-ad-renderer'];
 // Cosmetic blocking only for explicit ad placements, never the player or its ad markers.
 const twitchAds=['[data-a-target="display-ad"]','[data-test-selector="display-ad"]','[data-a-target="stream-display-ad"]','[data-a-target="sponsored-content"]'];
 const twitchMarker='[data-a-target="video-ad-label"],[data-test-selector="ad-banner-default-text"],[data-a-target="ad-countdown"],[data-test-selector="ad-countdown"],.player-ad-notice';
 function visible(node){
  if(!node||node.hidden||node.getAttribute?.('aria-hidden')==='true'||!node.getClientRects?.().length)return false;
  try{const css=window.getComputedStyle?.(node);return !css||(css.display!=='none'&&css.visibility!=='hidden'&&css.visibility!=='collapse'&&css.opacity!=='0');}catch{return false;}
 }
 function selectAll(root,selector){try{return Array.from(root?.querySelectorAll?.(selector)||[]);}catch{return [];}}
 // Netflix exposes a dedicated, language-independent intro control.
 // Never use a generic Skip, Next Episode, recap or credits button.
 if(netflix){
  const actionable='button,[role="button"],input[type="button"],tp-yt-paper-button';
  function hitTarget(node){
   // For a foreground page, do not activate a button obscured by a consent
   // dialog or the player's own overlay. A child icon/text is a valid hit.
   if(typeof document.elementFromPoint!=='function'||typeof node.getBoundingClientRect!=='function'||document.hidden)return node;
   try{
    const r=node.getBoundingClientRect();if(r.width<=0||r.height<=0)return null;
    const w=window.innerWidth||document.documentElement.clientWidth,h=window.innerHeight||document.documentElement.clientHeight;
    for(const [x,y] of [[.5,.5],[.25,.5],[.75,.5]]){
     const cx=r.left+r.width*x,cy=r.top+r.height*y;
     if(cx<0||cy<0||cx>=w||cy>=h)continue;
     let hit=document.elementFromPoint(cx,cy);
     const tree=node.getRootNode?.();
     if(tree?.host&&hit===tree.host&&typeof tree.elementFromPoint==='function')hit=tree.elementFromPoint(cx,cy);
     if(hit&&(hit===node||node.contains?.(hit)))return hit;
    }
    return null;
   }catch{return null;}
  }
  function enabledIntro(node){
   if(!visible(node)||node.disabled||node.isConnected===false||typeof node.click!=='function'||node.getAttribute?.('aria-disabled')==='true'||node.closest?.('[hidden],[inert],[aria-disabled="true"],:disabled'))return false;
   if(node.parentElement?.closest('[aria-hidden="true"]')&&(document.hidden||!document.elementFromPoint||!node.getBoundingClientRect))return false;
   try{
    if(node.checkVisibility&&!node.checkVisibility({opacityProperty:true,visibilityProperty:true}))return false;
    return !!hitTarget(node);
   }catch{return false;}
  }
  function pressIntro(node,retry){
   if(!enabledIntro(node))return false;
   // Prefer the standard HTML click. If the control remains visible on the
   // next retry, also deliver the ordinary pointer/mouse press-release events
   // on the exact hit-tested control for layouts listening to those events.
   // Never fabricate trusted input or click a different element.
   if(retry&&typeof window.MouseEvent==='function'){
    const hit=hitTarget(node);if(!hit)return false;
    const r=hit.getBoundingClientRect?.()||node.getBoundingClientRect?.();
    const common={bubbles:true,cancelable:true,composed:true,view:window,button:0,clientX:r?r.left+r.width/2:0,clientY:r?r.top+r.height/2:0};
    try{
     if(typeof window.PointerEvent==='function')hit.dispatchEvent(new window.PointerEvent('pointerdown',{...common,pointerId:1,pointerType:'mouse',isPrimary:true,buttons:1}));
     hit.dispatchEvent(new window.MouseEvent('mousedown',{...common,buttons:1}));
     if(typeof window.PointerEvent==='function')hit.dispatchEvent(new window.PointerEvent('pointerup',{...common,pointerId:1,pointerType:'mouse',isPrimary:true,buttons:0}));
     hit.dispatchEvent(new window.MouseEvent('mouseup',{...common,buttons:0}));
    }catch{}
    if(!enabledIntro(node))return true;
    // A delegated listener can require the actual inner label as its target.
    if(hit!==node&&hitTarget(node)===hit&&typeof hit.click==='function'){
     try{hit.click();return true;}catch{}
    }
   }
   try{node.click();return true;}catch{return false;}
  }
  const intro='[data-uia="player-skip-intro"],[data-uia="skip-intro"],.skip-credits.skip-credits-intro,.watch-video button[aria-label="Skip Intro" i]';
  let last=null,enabled=false;
  function checkIntro(){
   if(!enabled||document.hidden||!/(^|\/)watch\/\d+/.test(location.pathname)){last=null;return;}
   const video=document.querySelector('.watch-video video')||document.querySelector('video');
   if(!video||video.paused||video.ended||video.error||!visible(video))return;
   for(const item of selectAll(document,intro)){
    const button=item.matches(actionable)?item:item.querySelector(actionable)||item.closest(actionable);
    if(!button||!enabledIntro(button))continue;
    const now=Date.now(),same=last?.button===button&&last.path===location.pathname&&last.video===video;
    if(same&&(last.tries>=3||now-last.at<1100))return;
    last={button,video,path:location.pathname,at:now,tries:same?last.tries+1:1};
    pressIntro(button,same);return;
   }
   last=null;
  }
  window.__velocityAds=(_yt,_tw,_twBlock,_ytBlock,_ytSkip,skipIntro=false)=>{
   enabled=!!skipIntro;
   if(!enabled){if(timer!==null)clearInterval(timer);timer=null;last=null;return;}
   if(timer===null)timer=setInterval(checkIntro,650);
   checkIntro();
  };
  document.addEventListener('visibilitychange',checkIntro);
  return;
 }
 function playingVideo(player){
  const first=player?.querySelector('video');
  if(!yt||!first)return first;
  const videos=selectAll(player,'video');
  if(videos.length<2)return first;
  return videos.find(v=>!v.paused&&!v.ended&&visible(v))||videos.find(visible)||first;
 }
 // Only inspect the current player. A banner or a button elsewhere on
 // the page is never evidence that the media itself is an ad.
 const badge='.ytp-ad-simple-ad-badge,.ytp-ad-badge,.ytp-ad-preview-container,.ytp-ad-preview-text,.ytp-ad-timed-pie-countdown,.ytp-ad-player-overlay-instream-info,.ytp-ad-visit-advertiser-button,.ytp-ad-text,.ytp-ad-duration-remaining,.ytp-ad-player-overlay-layout__ad-info-container';
 function adEvidence(player,v){
  const markers=selectAll(player,badge).filter(visible);
  if(!markers.length)return false;
  // If the ad clock is available, a different end time suggests a joined
  // stream or a player switching back to content. Never seek that timeline.
  const clock=markers.find(n=>n.classList?.contains('ytp-ad-duration-remaining'));
  const m=clock?.textContent?.match(/(\d{1,3}):(\d\d)\s*$/);
  return !m||Math.abs(+m[1]*60+Number(m[2])-(v.duration-v.currentTime))<=3;
 }
 function resetBreak(){probe=null;attempt=null;breakSrc='';}
 function advanceAd(player,v,now){
  const src=v.currentSrc,end=v.duration,time=v.currentTime;
  if(attempt&&attempt.src===src){
   if(attempt.failed)return 'error';
   if(time>=end-.2||v.ended)return 'advanced';
   return now-attempt.at<1200?'seeking':'error';
  }
  if(!src||src===contentSrc||src!==breakSrc||v.srcObject||v.paused||v.seeking||v.ended||
     v.readyState<2||document.hidden||!player.contains(v)||!visible(v)||!player.classList.contains('ad-showing')||
     !Number.isFinite(end)||!(end>0&&end<=180&&time>=0&&time<end-.2)||
     !adEvidence(player,v)||selectAll(player,'video').some(o=>o!==v&&!o.paused&&!o.ended&&visible(o))){
   probe=null;return 'not_ready';
  }
  // Require progressing playback on two samples of the same clip. Check
  // the final seekable range, as streamed media may expose several ranges.
  if(!probe||probe.player!==player||probe.video!==v||probe.src!==src||probe.end!==end||
     now-probe.at>1400||time<probe.time||time-probe.time>20){
   probe={player,video:v,src,end,time,at:now};return 'checking';
  }
  if(now-probe.at<90||time<=probe.time)return 'checking';
  const target=end-.05;
  try{
   const r=v.seekable,i=r.length-1;
   if(i<0||r.start(i)>target||r.end(i)<target)return 'not_ready';
   restore();
   if(v.currentSrc!==src||v.duration!==end||!player.classList.contains('ad-showing')||!player.contains(v))return 'not_ready';
   attempt={src,at:now};
   v.currentTime=target;
   return 'seeking';
  }catch{attempt={src,at:now,failed:true};return 'error';}
 }
 function watchPlayer(player){
  if(!yt||!autoSkip)player=null;
  if(observedPlayer===player)return;
  playerObserver?.disconnect();playerObserver=null;observedPlayer=player;
  if(!player||typeof MutationObserver!=='function')return;
  // Listen only for entering/leaving an ad, not every control mutation.
  let showing=player.classList.contains('ad-showing');
  playerObserver=new MutationObserver(()=>{
   const active=player.classList.contains('ad-showing');
   if(active===showing||observedPlayer!==player)return;
   showing=active;
   if(!active){restore();resetBreak();}
   tick();
  });
  playerObserver.observe(player,{attributes:true,attributeFilter:['class']});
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
  if(embedded&&(document.hidden||window.innerWidth<2||window.innerHeight<2)){restore();probe=null;watchPlayer(null);poll(750);return;}
  const player=yt?(document.querySelector('#movie_player')||document.querySelector('.html5-video-player')||document.querySelector('ytm-player')):document.querySelector('[data-a-target="video-player"]');
  const v=playingVideo(player);
  if(yt&&(v?.error||visible(document.querySelector('ytd-enforcement-message-view-model,yt-enforcement-message-view-model')))){
   restore();probe=null;watchPlayer(null);skipState='blocked';poll(750);return;
  }
  const ad=yt?(player?.classList.contains('ad-showing')||player?.classList.contains('ad-interrupting')):
   visible(player?.querySelector(twitchMarker))||visible(document.querySelector(twitchMarker))||
   selectAll(document,twitchMarker).some(visible);
  watchPlayer(player);
  const now=Date.now();
  if(!ad||!v){
   restore();probe=null;
   if(!ad){
    resetBreak();
    if(yt&&v?.currentSrc&&!v.paused&&!v.ended&&v.currentTime>0)contentSrc=v.currentSrc;
   }
   skipState=ad?'not_ready':'waiting';poll(750);return;
  }
  poll(150);
  if(saved&&(saved.video!==v||saved.src!==v.currentSrc))restore();
  if(yt){
   const src=v.currentSrc;
   if(!breakSrc&&src&&src!==contentSrc&&player.classList.contains('ad-showing')&&!v.paused&&v.readyState>=2)breakSrc=src;
   if((src&&src===contentSrc)||(breakSrc&&src!==breakSrc)||v.ended){
    restore();probe=null;skipState='not_ready';return;
   }
   skipState=autoSkip?advanceAd(player,v,now):'off';
   if(skipState==='seeking'||skipState==='advanced'){restore();return;}
  }
  if(!accelerate){restore();return;}
  if(!saved)saved={video:v,src:v.currentSrc,muted:v.muted,rate:v.playbackRate,forced:null,lastTime:v.currentTime,lastProgress:now,gaveUp:false,step:0};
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
  if((accelerate||autoSkip)&&timer===null){poll(autoSkip?400:750);tick();}
  if(!accelerate&&!autoSkip){if(timer!==null){clearInterval(timer);timer=null;}resetBreak();watchPlayer(null);restore();}
 }
 function navigation(){restore();resetBreak();watchPlayer(null);skipState='waiting';sync();tick();}
 window.__velocityAds=(youtube,twitch,twitchBlock=false,youtubeBlock=youtube,youtubeSkip=youtube)=>{
  const wasSkip=autoSkip,wasPolling=timer!==null;accelerate=Boolean(yt?youtube:twitch);autoSkip=Boolean(yt&&youtubeSkip);if(!accelerate)restore();block=Boolean(yt?youtubeBlock:twitchBlock);sync();if(autoSkip&&!wasSkip&&wasPolling)tick();if(!autoSkip){probe=null;skipState='off';watchPlayer(null);}
 };
 window.__velocityAdsCheck=()=>{if(!autoSkip)return 'off';try{tick();return skipState;}catch{return 'error';}};
 document.addEventListener('visibilitychange',()=>{sync();tick();});window.addEventListener('pageshow',navigation);document.addEventListener('yt-navigate-finish',navigation);
})();
