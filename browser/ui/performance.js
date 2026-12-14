// Runs only inside website renderers. No browser bridge, timers or network requests.
(()=>{
  if (typeof window.__velocityMotion === 'function') return;
  let enabled=false, sheet=null, style=null, waiting=false;
  const css=`*,*::before,*::after{animation-duration:0.001ms!important;animation-delay:0ms!important;animation-iteration-count:1!important;transition-duration:0.001ms!important;transition-delay:0ms!important;scroll-behavior:auto!important;view-transition-name:none!important;}html{scroll-behavior:auto!important;}::view-transition-group(*),::view-transition-old(*),::view-transition-new(*){animation-duration:0.001ms!important;}`;
  const isYouTube=location.hostname==='www.youtube.com'||location.hostname==='youtube.com'||location.hostname==='m.youtube.com';
  function pausePreview(e){const v=e.target;if(enabled&&isYouTube&&v instanceof HTMLVideoElement&&(v.muted||v.volume===0)&&v.closest('ytd-moving-thumbnail-renderer,ytd-video-preview')&&!v.closest('#movie_player'))v.pause();}
  function apply(){
    if(!enabled)return;
    if(!document.documentElement){if(!waiting){waiting=true;document.addEventListener('DOMContentLoaded',()=>{waiting=false;apply();},{once:true});}return;}
    if(!sheet&&!style){try{sheet=new CSSStyleSheet();sheet.replaceSync(css);document.adoptedStyleSheets=[...document.adoptedStyleSheets,sheet];}catch{sheet=null;style=document.createElement('style');style.textContent=css;(document.head||document.documentElement).append(style);}}
    if(isYouTube){document.addEventListener('play',pausePreview,true);document.querySelectorAll('ytd-moving-thumbnail-renderer video,ytd-video-preview video').forEach(v=>pausePreview({target:v}));}
  }
  window.__velocityMotion=on=>{enabled=!!on;if(enabled){apply();return;}if(sheet){document.adoptedStyleSheets=document.adoptedStyleSheets.filter(x=>x!==sheet);sheet=null;}if(style){style.remove();style=null;}document.removeEventListener('play',pausePreview,true);};
})();

// Conservative sleep guard: no privileged bridge, no timers, no inspection of input values.
(()=>{
  if (typeof window.__velocityCanSleep === 'function') return;
  let edited=false, mediaAccess=false;
  document.addEventListener('input',e=>{if(e.isTrusted)edited=true;},true);
  document.addEventListener('change',e=>{if(e.isTrusted)edited=true;},true);
  document.addEventListener('submit',()=>{edited=true;},true);
  // Observe calls to capture APIs without changing their return values. If wrapping is unavailable,
  // mark this page conservatively when it already exposes live media in the DOM.
  try{const devices=navigator.mediaDevices;for(const name of ['getUserMedia','getDisplayMedia']){const original=devices?.[name];if(typeof original==='function'){devices[name]=function(...args){mediaAccess=true;return Reflect.apply(original,this,args);};}}}catch{}
  // A page that creates a peer connection may be in a call even while silent.
  // Keep it protected for the rest of that document's lifetime.
  try {
    for(const name of ['RTCPeerConnection','webkitRTCPeerConnection']){
      const ctor=window[name];if(typeof ctor!=='function')continue;
      window[name]=new Proxy(ctor,{construct(target,args,newTarget){mediaAccess=true;return Reflect.construct(target,args,newTarget);}});
    }
  } catch {}
  window.__velocityCanSleep=()=>!edited&&!mediaAccess&&!document.pictureInPictureElement&&!document.fullscreenElement&&navigator.mediaSession?.playbackState!=='playing'&&!document.querySelector('iframe, [contenteditable="true"], canvas, input[type="file"]')&&![...document.querySelectorAll('video,audio')].some(v=>!v.paused&&!v.ended||v.srcObject);
})();
