(()=>{
 const host=location.hostname,embedded=window.top!==window;
 const yt=/(^|\.)youtube\.com$/.test(host)||/^(www\.)?youtube-nocookie\.com$/.test(host);
 const tw=/(^|\.)twitch\.tv$/.test(host),netflix=host==='www.netflix.com'||host==='netflix.com';
 if(embedded&&!(yt&&location.pathname?.startsWith('/embed/')))return;
 if((!yt&&!tw&&!netflix)||window.__velocityAds)return;
 let accelerate=false,autoSkip=false,block=false,timer=null,interval=0,style=null,saved=null,waiting=false,lastSkip=null,skipState='waiting',skipHoldUntil=0,playerObserver=null,observedPlayer=null,observerPending=false;
 const speeds=[15,8,4,2,1];
 let contentSrc='',finishedSrc='';
 const youtubeAds=['ytd-display-ad-renderer','ytd-promoted-sparkles-web-renderer','ytd-promoted-video-renderer','ytd-ad-slot-renderer','ytd-in-feed-ad-layout-renderer','ytd-banner-promo-renderer','ytd-action-companion-ad-renderer'];
 // Cosmetic blocking only for explicit ad placements, never the player or its ad markers.
 const twitchAds=['[data-a-target="display-ad"]','[data-test-selector="display-ad"]','[data-a-target="stream-display-ad"]','[data-a-target="sponsored-content"]'];
 const twitchMarker='[data-a-target="video-ad-label"],[data-test-selector="ad-banner-default-text"],[data-a-target="ad-countdown"],[data-test-selector="ad-countdown"],.player-ad-notice';
 function visible(node){
  if(!node||node.hidden||node.getAttribute?.('aria-hidden')==='true'||!node.getClientRects?.().length)return false;
  try{const css=window.getComputedStyle?.(node);return !css||(css.display!=='none'&&css.visibility!=='hidden'&&css.visibility!=='collapse'&&css.opacity!=='0');}catch{return false;}
 }
 // Match the actual enabled player control, not a generic link or a label.
 const skipClass='.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-ad-skip-button-modern-overlay,ytm-skip-ad-button,#skip-ad-button,[data-testid="skip-ad-button"],[data-test-id="skip-ad-button"]';
 const skipArea='.ytp-ad-skip-button-container,.ytp-ad-skip-button-slot,.ytp-ad-player-overlay-layout,.ytp-ad-player-overlay,.ytp-ad-module,.ytp-ad-overlay-container,ytm-skip-ad-button';
 const actionable='button,[role="button"],input[type="button"],tp-yt-paper-button';
 const skipLabel='.ytp-skip-ad-button__text,.ytp-ad-skip-button-text,.ytp-ad-skip-button-modern-text';
 const candidates=skipClass+','+skipArea+','+skipLabel;
 const namedSelector='button[aria-label="skip ad" i],button[aria-label="skip ads" i],button[aria-label="skip advertisement" i],[role="button"][aria-label="skip ad" i],button[title="skip ad" i]';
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
 function enabledSkip(node){
  if(!visible(node)||node.disabled||node.isConnected===false||typeof node.click!=='function'||node.getAttribute?.('aria-disabled')==='true'||node.closest?.('[hidden],[inert],[aria-disabled="true"],:disabled'))return false;
  // The player sometimes hides its chrome from accessibility while the
  // separate ad control is still drawn. Require a real foreground hit then.
  if(node.parentElement?.closest('[aria-hidden="true"]')&&(document.hidden||!document.elementFromPoint||!node.getBoundingClientRect))return false;
  try{
   if(node.checkVisibility&&!node.checkVisibility({opacityProperty:true,visibilityProperty:true}))return false;
   return !!hitTarget(node);
  }catch{return false;}
 }
 function skipName(node,short=false){
  const labels=[node.getAttribute?.('aria-label'),node.getAttribute?.('title'),node.value,node.textContent];
  return labels.some(value=>{
   const name=String(value||'').trim().replace(/\s+/g,' ').toLowerCase();
   return /^(skip (this )?(ad|ads|advertisement|advertisements))$/.test(name)||(short&&name==='skip');
  });
 }
 function selectAll(root,selector){try{return Array.from(root?.querySelectorAll?.(selector)||[]);}catch{return [];}}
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
    if(!button||!enabledSkip(button))continue;
    const now=Date.now(),same=last?.button===button&&last.path===location.pathname&&last.video===video;
    if(same&&(last.tries>=3||now-last.at<1100))return;
    last={button,video,path:location.pathname,at:now,tries:same?last.tries+1:1};
    clickSkip(button,same);return;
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
 function findSkip(player,ad){
  // Prefer a real button over nested decorative overlays, even if the
  // player has not added its ad class yet. Avoid scanning unrelated controls.
  const direct='button.ytp-skip-ad-button,button.ytp-ad-skip-button,button.ytp-ad-skip-button-modern,.ytp-skip-ad-button button,.ytp-ad-skip-button-container button,.ytp-ad-skip-button-slot button,button[data-testid="skip-ad-button"]';
  for(const b of selectAll(player,direct)){
   if((b.matches?.(skipClass)||skipName(b,true))&&enabledSkip(b))return {node:b,seen:true};
  }
  let seen=false;
  const known=new Set([...selectAll(player,candidates),...selectAll(document,candidates)]);
  const labelled=new Set();
  for(const n of known)if(n.matches?.(skipLabel)){
   const target=n.closest?.(actionable);
   if(target&&skipName(n,true)){known.add(target);labelled.add(target);}
  }
  // Some newer layouts expose the real control in an open shadow root.
  for(const node of [...known])if(node.shadowRoot)for(const button of selectAll(node.shadowRoot,actionable))if(skipName(button,true)||button.matches?.(skipClass))known.add(button);
  for(const node of known){
   const exact=node.matches?.(skipClass),self=node.matches?.(actionable);
   const children=[...selectAll(node,actionable),...selectAll(node.shadowRoot,actionable)];
   const buttons=self?[node,...children]:children;
   if(buttons.length){
    for(const button of buttons){
     if(!(button===node&&exact)&&!button.matches?.(skipClass)&&!labelled.has(button)&&!skipName(button,true)&&!(exact&&buttons.length===1))continue;
     seen=seen||visible(button);if(enabledSkip(button))return {node:button,seen:true};
    }
   }else if(exact){
    seen=seen||visible(node);if(enabledSkip(node))return {node,seen:true};
   }
  }
  // Exact accessible name fallback for a newly introduced player button.
  // Only search outside the player during an explicit ad or in an ad area.
  const named=[...selectAll(player,actionable),...selectAll(document,namedSelector).filter(n=>ad||n.closest?.(skipArea))];
  for(const button of new Set(named)){
   if(!skipName(button,Boolean(ad||button.closest?.(skipArea))))continue;
   seen=seen||visible(button);if(enabledSkip(button))return {node:button,seen:true};
  }
  return {node:null,seen:Boolean(seen)};
 }
 function clickSkip(node,retry){
  if(!enabledSkip(node))return false;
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
   if(!enabledSkip(node))return true;
   // A delegated listener can require the actual inner label as its target.
   if(hit!==node&&hitTarget(node)===hit&&typeof hit.click==='function'){
    try{hit.click();return true;}catch{}
   }
  }
  try{node.click();return true;}catch{return false;}
 }
 function playingVideo(player){
  const first=player?.querySelector('video');
  if(!yt||!first)return first;
  const videos=selectAll(player,'video');
  if(videos.length<2)return first;
  return videos.find(v=>!v.paused&&!v.ended&&visible(v))||videos.find(visible)||first;
 }
 // A dispatched click can be ignored. Only finish a short, separately
 // seekable ad if the same enabled control and media survived the click.
 function finishAd(attempt,player,button,v,now){
  if(!v||!attempt.marked||attempt.node!==button||attempt.video!==v||attempt.player!==player||
     !attempt.src||attempt.src!==v.currentSrc||attempt.src===contentSrc||attempt.src===finishedSrc||
     now-attempt.at>1800||document.hidden||v.error||v.ended||v.paused||v.seeking||v.srcObject||
     v.readyState<2||!visible(v)||!player.contains?.(button)||!player.contains(v)||
     !(button.matches?.(skipClass)||button.closest?.(skipArea))||!enabledSkip(button))return false;
  const end=v.duration,progress=v.currentTime-attempt.time;
  if(!(end>0&&end<=180&&end===attempt.duration&&v.currentTime<end-.1&&progress>0&&progress<4))return false;
  try{
   const ranges=v.seekable;
   if(!ranges||ranges.length!==1||ranges.start(0)>v.currentTime||ranges.end(0)<end-.05)return false;
   if(selectAll(player,'video').some(other=>other!==v&&!other.paused&&!other.ended&&visible(other)))return false;
   v.currentTime=end-.05;
   finishedSrc=attempt.src;
   return true;
  }catch{return false;}
 }
 function watchPlayer(player){
  if(!yt||!autoSkip)player=null;
  if(observedPlayer===player)return;
  playerObserver?.disconnect();playerObserver=null;observedPlayer=player;
  if(!player||typeof MutationObserver!=='function')return;
  // Observe only the current player, not the document. Coalesce bursts and
  // keep the existing timer for controls mounted outside the player.
  playerObserver=new MutationObserver(records=>{
   if(observerPending||!autoSkip)return;
   const relevant=records.some(r=>r.target===player||r.target?.matches?.(candidates+','+namedSelector)||
    (r.type==='childList'&&Array.from(r.addedNodes).some(n=>n.matches?.(candidates+','+namedSelector)||n.querySelector?.(candidates+','+namedSelector))));
   if(!relevant)return;
   observerPending=true;setTimeout(()=>{observerPending=false;if(autoSkip)tick();},60);
  });
  playerObserver.observe(player,{subtree:true,childList:true,attributes:true,attributeFilter:['class','hidden','aria-disabled','aria-label','disabled']});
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
  if(embedded&&(document.hidden||window.innerWidth<2||window.innerHeight<2)){restore();lastSkip=null;watchPlayer(null);poll(750);return;}
  const player=yt?(document.querySelector('#movie_player')||document.querySelector('.html5-video-player')||document.querySelector('ytm-player')):document.querySelector('[data-a-target="video-player"]');
  const v=playingVideo(player);
  // Do not mask enforcement or change media while the service refuses playback.
  if(yt&&visible(document.querySelector('ytd-enforcement-message-view-model,yt-enforcement-message-view-model'))){restore();lastSkip=null;watchPlayer(null);skipState='blocked';poll(750);return;}
  // Twitch can mount the ad countdown beside the video-player element.
  // Do not infer an ad from a generic banner, chat message, or video URL.
  const ad=yt?(player?.classList.contains('ad-showing')||player?.classList.contains('ad-interrupting')):
   visible(player?.querySelector(twitchMarker))||visible(document.querySelector(twitchMarker))||
   Array.from(document.querySelectorAll?.(twitchMarker)||[]).some(visible);
  watchPlayer(player);
  const now=Date.now();
  if(yt&&!autoSkip)skipState='off';
  if(yt&&autoSkip){
   const found=findSkip(player,ad),skip=found.node;
   skipState=found.seen?'not_ready':'waiting';
   if(skip){
    // A public Skip Ad button is sufficient evidence to click it, even if the
    // player hasn't marked the ad yet or temporarily has no video element.
    poll(150);
    skipState='not_ready';
    if(!lastSkip||lastSkip.node!==skip||lastSkip.player!==player||(ad&&!lastSkip.startedInAd)){
     // Restore once. Re-resolve in case the speed change replaced the control.
     restore();skipHoldUntil=now+1400;
     const actual=findSkip(player,ad).node;
     if(actual){
      lastSkip={node:actual,player,video:v,src:v?.currentSrc,time:v?.currentTime,duration:v?.duration,
       startedInAd:!!ad,marked:!!ad,at:now,retryAt:now};
      skipState=clickSkip(actual,false)?'clicked':'error';
     }
     return;
    }
    skipState='clicked';
    if(!ad||lastSkip.video!==v||lastSkip.src!==v?.currentSrc||
       (Number.isFinite(lastSkip.duration)&&lastSkip.duration!==v?.duration)){
     restore();lastSkip.marked=false;
    }
    if(now-lastSkip.at<450)return;
    if(ad&&finishAd(lastSkip,player,skip,v,now)){restore();return;}
    if(now-lastSkip.retryAt>=650){
     lastSkip.retryAt=now;
     skipState=clickSkip(skip,true)?'clicked':'error';
     // Click handlers can synchronously switch back to ordinary playback.
     if(skip.isConnected===false||!player?.classList.contains('ad-showing')&&!player?.classList.contains('ad-interrupting'))restore();
     return;
    }
    // If seeking isn't safe (e.g. a live stream), keep the user's chosen
    // acceleration active instead of holding normal speed on every retry.
    if(!accelerate||!ad||!lastSkip.marked||!v||v.error||v.ended||
       (v.currentSrc&&(v.currentSrc===contentSrc||v.currentSrc===finishedSrc))){restore();return;}
    skipHoldUntil=0;
   }else{
    lastSkip=null;
   }
  }
  if(yt&&!ad&&v?.currentSrc){contentSrc=v.currentSrc;finishedSrc='';}
  // A stale video error must not suppress a visible public Skip button.
  // It still prevents acceleration or other media changes.
  if(yt&&v?.error){restore();skipState='waiting';poll(autoSkip?400:750);return;}
  if(!player||!v||!ad){restore();lastSkip=null;poll(autoSkip?400:750);return;}
  poll(150);
  if(saved&&saved.video!==v)restore();
  if(!accelerate||now<skipHoldUntil){restore();return;}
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
  if((accelerate||autoSkip)&&timer===null){poll(autoSkip?400:750);tick();}
  if(!accelerate&&!autoSkip){if(timer!==null){clearInterval(timer);timer=null;}lastSkip=null;skipHoldUntil=0;watchPlayer(null);restore();}
 }
 function navigation(){restore();lastSkip=null;contentSrc='';finishedSrc='';skipHoldUntil=0;watchPlayer(null);skipState='waiting';sync();tick();}
 window.__velocityAds=(youtube,twitch,twitchBlock=false,youtubeBlock=youtube,youtubeSkip=youtube)=>{
  const wasSkip=autoSkip,wasPolling=timer!==null;accelerate=Boolean(yt?youtube:twitch);autoSkip=Boolean(yt&&youtubeSkip);if(!accelerate)restore();block=Boolean(yt?youtubeBlock:twitchBlock);sync();if(autoSkip&&!wasSkip&&wasPolling)tick();if(!autoSkip){lastSkip=null;skipState='off';skipHoldUntil=0;watchPlayer(null);}
 };
 window.__velocityAdsCheck=()=>{if(!autoSkip)return 'off';try{tick();return skipState;}catch{return 'error';}};
 document.addEventListener('visibilitychange',()=>{sync();tick();});window.addEventListener('pageshow',navigation);document.addEventListener('yt-navigate-finish',navigation);
})();
