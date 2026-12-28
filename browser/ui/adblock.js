(()=>{
 const host=location.hostname,embedded=window.top!==window;
 const yt=/(^|\.)youtube\.com$/.test(host)||/^(www\.)?youtube-nocookie\.com$/.test(host);
 const tw=/(^|\.)twitch\.tv$/.test(host),netflix=host==='www.netflix.com'||host==='netflix.com';
 if(embedded&&!(yt&&location.pathname?.startsWith('/embed/')))return;
 if((!yt&&!tw&&!netflix)||window.__velocityAds)return;
 let accelerate=false,autoSkip=false,block=false,timer=null,interval=0,style=null,saved=null,waiting=false,skipState='waiting',playerObserver=null,observedPlayer=null;
 const speeds=[15,8,4,2,1];
 let contentSrc='',attempt=null,breakSrc='';
 const youtubeAds=['ytd-display-ad-renderer','ytd-promoted-sparkles-web-renderer','ytd-promoted-video-renderer','ytd-ad-slot-renderer','ytd-in-feed-ad-layout-renderer','ytd-banner-promo-renderer','ytd-action-companion-ad-renderer'];
 // Cosmetic blocking only for explicit ad placements, never the player or its ad markers.
 const twitchAds=['[data-a-target="display-ad"]','[data-test-selector="display-ad"]','[data-a-target="stream-display-ad"]','[data-a-target="sponsored-content"]'];
 const twitchMarker='[data-a-target="video-ad-label"],[data-test-selector="ad-banner-default-text"],[data-a-target="ad-countdown"],[data-test-selector="ad-countdown"],.player-ad-notice';
 function visible(node){
  if(!node||node.hidden||node.getAttribute?.('aria-hidden')==='true'||!node.getClientRects?.().length)return false;
  try{const css=window.getComputedStyle?.(node);return !css||(css.display!=='none'&&css.visibility!=='hidden'&&css.visibility!=='collapse'&&css.opacity!=='0');}catch{return false;}
 }
 function selectAll(root,selector){try{return Array.from(root?.querySelectorAll?.(selector)||[]);}catch{return [];}}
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
 function enabledButton(node){
  if(!visible(node)||node.disabled||node.isConnected===false||typeof node.click!=='function'||node.getAttribute?.('aria-disabled')==='true'||node.closest?.('[hidden],[inert],[aria-disabled="true"],:disabled'))return false;
  if(node.parentElement?.closest('[aria-hidden="true"]')&&(document.hidden||!document.elementFromPoint||!node.getBoundingClientRect))return false;
  try{
   if(node.checkVisibility&&!node.checkVisibility({opacityProperty:true,visibilityProperty:true}))return false;
   return !!hitTarget(node);
  }catch{return false;}
 }
 function pressButton(node,retry){
  if(!enabledButton(node))return false;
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
   if(!enabledButton(node))return true;
   // A delegated listener can require the actual inner label as its target.
   if(hit!==node&&hitTarget(node)===hit&&typeof hit.click==='function'){
    try{hit.click();return true;}catch{}
   }
  }
  try{node.click();return true;}catch{return false;}
 }
 // Netflix exposes a dedicated, language-independent intro control.
 // Never use a generic Skip, Next Episode, recap or credits button.
 if(netflix){
  const intro='[data-uia="player-skip-intro"],[data-uia="skip-intro"],.skip-credits.skip-credits-intro,.watch-video button[aria-label="Skip Intro" i]';
  let last=null,enabled=false;
  function checkIntro(){
   if(!enabled||document.hidden||!/(^|\/)watch\/\d+/.test(location.pathname)){last=null;return;}
   const video=document.querySelector('.watch-video video')||document.querySelector('video');
   if(!video||video.paused||video.ended||video.error||!visible(video))return;
   for(const item of selectAll(document,intro)){
    const button=item.matches(actionable)?item:item.querySelector(actionable)||item.closest(actionable);
    if(!button||!enabledButton(button))continue;
    const now=Date.now(),same=last?.button===button&&last.path===location.pathname&&last.video===video;
    if(same&&(last.tries>=3||now-last.at<1100))return;
    last={button,video,path:location.pathname,at:now,tries:same?last.tries+1:1};
    pressButton(button,same);return;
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
 // The Skip control can outlive the video, including its ended event.
 // Button activation is independent of acceleration, duration and seekability.
 const exact='.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern,ytm-skip-ad-button,#skip-ad-button,[data-testid="skip-ad-button"],[data-test-id="skip-ad-button"]';
 const slot='.ytp-ad-skip-button-container,.ytp-ad-skip-button-slot,.ytp-skip-ad-button-container,.ytp-ad-skip-button-modern-overlay';
 const label='.ytp-skip-ad-button__text,.ytp-ad-skip-button-text,.ytp-ad-skip-button-modern-text';
 const candidates=exact+','+slot+','+label;
 const named='button[aria-label^="skip" i],[role="button"][aria-label^="skip" i],button[title^="skip" i]';
 const adPlaying=p=>!!(p?.classList.contains('ad-showing')||p?.classList.contains('ad-interrupting'));
 function skipName(b,short){
  const names=[b.getAttribute?.('aria-label'),b.getAttribute?.('title'),b.textContent];
  return names.some(s=>{const n=(s||'').trim().replace(/\s+/g,' ').toLowerCase();
   return /^(skip (this )?(ads?|advertisements?))$/.test(n)||(short&&n==='skip');});
 }
 function skipControl(player){
  const seen=new Set();
  let pending=false;
  function accept(b,known=false){
   if(!b||seen.has(b))return null;
   seen.add(b);
   if(b.closest?.('a[href],form,[role="link"]')||(!known&&!skipName(b,true)))return null;
   pending=true;
   return enabledButton(b)?b:null;
  }
  function scan(root){
   for(const n of selectAll(root,candidates)){
    const specific=n.matches?.(exact);
    if(n.matches?.(actionable)){
     const b=accept(n,specific);if(b)return b;
    }else if(n.matches?.(label)){
     const b=accept(n.closest?.(actionable),skipName(n,true));if(b)return b;
    }else{
     const children=[...selectAll(n,actionable),...selectAll(n.shadowRoot,actionable)];
     for(const child of children){
      const b=accept(child,child.matches?.(exact)||(specific&&children.length===1));if(b)return b;
     }
     if(!children.length&&specific){const b=accept(n,true);if(b)return b;}
    }
   }
   return null;
  }
  let button=scan(player);
  if(!button&&adPlaying(player))button=scan(document);
  if(!button&&adPlaying(player)){
   for(const n of selectAll(player,named+','+actionable)){
    if(!skipName(n,true))continue;
    button=accept(n);if(button)break;
   }
  }
  return {button,pending};
 }
 function resetBreak(){attempt=null;breakSrc='';}
 function pressSkip(player,now){
  const {button,pending}=skipControl(player);
  if(!button){
   attempt=null;
   skipState=pending?'not_ready':adPlaying(player)?'countdown':'waiting';
   return false;
  }
  if(!attempt||attempt.button!==button||attempt.player!==player)
   attempt={player,button,tries:0,at:0,nativeAt:0,nativeCount:0};
  if(attempt.tries&&now-attempt.at<450)return false;
  if(attempt.tries>=2){skipState='remaining';return false;}
  const retry=attempt.tries>0;
  attempt.tries++;attempt.at=now;
  skipState=pressButton(button,retry)?'pressed':'error';
  // The click may synchronously switch the player to the next video.
  // Let the player settle before writing any media properties.
  if(!adPlaying(player)||button.isConnected===false||!visible(button))restore();
  return true;
 }
 // This is only a boolean request. The native host independently finds
 // and validates the button in the foreground view before any input.
 window.__velocitySkipPending=()=>{
  if(!yt||embedded||!autoSkip||!attempt||attempt.tries<2||document.hidden||
     !adPlaying(attempt.player)||!enabledButton(attempt.button))return false;
  const now=Date.now();
  if(now-attempt.at<300||attempt.nativeCount>=2||(attempt.nativeCount&&now-attempt.nativeAt<1400))return false;
  attempt.nativeAt=now;attempt.nativeCount++;return true;
 };
 function watchPlayer(player){
  if(!yt||!autoSkip)player=null;
  if(observedPlayer===player)return;
  playerObserver?.disconnect();playerObserver=null;observedPlayer=player;
  if(!player||typeof MutationObserver!=='function')return;
  let showing=adPlaying(player),queued=false;
  function observe(){playerObserver.observe(player,showing?{subtree:true,childList:true,attributes:true,
   attributeFilter:['disabled','aria-disabled','aria-label','hidden','class']}:{attributes:true,attributeFilter:['class']});}
  playerObserver=new MutationObserver(records=>{
   if(observedPlayer!==player)return;
   const active=adPlaying(player),changed=showing!==active;
   showing=active;
   if(changed)observe();
   if(changed&&!active){restore();resetBreak();}
   if(queued||(!changed&&!records.some(r=>r.type==='childList'
    ?Array.from(r.addedNodes).some(n=>n.matches?.(candidates+','+named)||n.querySelector?.(candidates+','+named))
    :r.target.matches?.(candidates+','+named))))return;
   queued=true;
   setTimeout(()=>{queued=false;if(autoSkip&&observedPlayer===player)tick();},25);
  });
  observe();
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
  if(embedded&&(document.hidden||window.innerWidth<2||window.innerHeight<2)){restore();attempt=null;watchPlayer(null);poll(750);return;}
  const player=yt?(document.querySelector('#movie_player')||document.querySelector('.html5-video-player')||document.querySelector('ytm-player')):document.querySelector('[data-a-target="video-player"]');
  if(yt&&visible(document.querySelector('ytd-enforcement-message-view-model,yt-enforcement-message-view-model'))){
   restore();attempt=null;watchPlayer(null);skipState='blocked';poll(750);return;
  }
  watchPlayer(player);
  const now=Date.now(),ad=yt?adPlaying(player):
   visible(player?.querySelector(twitchMarker))||visible(document.querySelector(twitchMarker))||
   selectAll(document,twitchMarker).some(visible);
  if(yt&&!player){attempt=null;skipState='waiting';}
  if(yt&&autoSkip&&player&&pressSkip(player,now)){poll(150);return;}
  const v=playingVideo(player);
  if(!ad||!v||v.error||v.ended){
   restore();
   if(!ad){
    breakSrc='';
    if(yt&&v?.currentSrc&&!v.paused&&!v.ended&&v.currentTime>0)contentSrc=v.currentSrc;
   }
   poll(ad||attempt?150:750);return;
  }
  poll(150);
  if(saved&&(saved.video!==v||saved.src!==v.currentSrc))restore();
  if(yt){
   const src=v.currentSrc;
   if(!breakSrc&&src&&src!==contentSrc&&player.classList.contains('ad-showing')&&!v.paused&&v.readyState>=2)breakSrc=src;
   if((src&&src===contentSrc)||(breakSrc&&src!==breakSrc)){restore();return;}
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
  const wasSkip=autoSkip,wasPolling=timer!==null;accelerate=Boolean(yt?youtube:twitch);autoSkip=Boolean(yt&&youtubeSkip);if(!accelerate)restore();block=Boolean(yt?youtubeBlock:twitchBlock);sync();if(autoSkip&&!wasSkip&&wasPolling)tick();if(!autoSkip){attempt=null;skipState='off';watchPlayer(null);}
 };
 window.__velocityAdsCheck=()=>{if(!autoSkip)return 'off';try{tick();return skipState;}catch{return 'error';}};
 document.addEventListener('visibilitychange',()=>{sync();tick();});window.addEventListener('pageshow',navigation);document.addEventListener('yt-navigate-finish',navigation);
})();
