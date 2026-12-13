(()=>{
 if(window.top!==window || !/(^|\.)youtube\.com$/.test(location.hostname))return;
 if(window.__velocityAds)return;
 let enabled=false, timer=null, observer=null, style=null, saved=null;
 const selectors=['ytd-display-ad-renderer','ytd-promoted-sparkles-web-renderer','ytd-promoted-video-renderer','ytd-ad-slot-renderer','ytd-in-feed-ad-layout-renderer','ytd-banner-promo-renderer','ytd-action-companion-ad-renderer','.ytp-ad-overlay-container'];
 function restore(){if(saved){const {video,muted,rate}=saved; if(video.muted===true)video.muted=muted;if(video.playbackRate===16)video.playbackRate=rate;saved=null;}}
 function tick(){if(!enabled)return; const p=document.querySelector('#movie_player');const v=p?.querySelector('video');if(!p||!v||!p.classList.contains('ad-showing')){restore();return;}if(saved&&saved.video!==v)restore();if(!saved)saved={video:v,muted:v.muted,rate:v.playbackRate};v.muted=true;const skip=p.querySelector('.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-ad-skip-button-container button');if(skip&&!skip.disabled&&skip.getClientRects().length){skip.click();return;}try{v.playbackRate=16;}catch{} }
 window.__velocityAds=on=>{on=Boolean(on);if(on===enabled)return;enabled=on;if(on){style=document.createElement('style');style.textContent=selectors.join(',')+'{display:none!important}';(document.head||document.documentElement).append(style);timer=setInterval(tick,350);tick();}else{clearInterval(timer);style?.remove();restore();}};
})();
