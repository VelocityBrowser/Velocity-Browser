// A trusted click on the actual page activates the runtime's native floating video player.
(()=>{
 if(window.top!==window||window.__velocityPipInstalled)return;
 window.__velocityPipInstalled=true;
 let host=null,button=null,selected=null,frame=0,lastX=-1,lastY=-1;
 const usable=v=>v instanceof HTMLVideoElement&&v.isConnected&&v.readyState>0&&v.videoWidth>0&&!v.disablePictureInPicture&&typeof v.requestPictureInPicture==='function';
 function rect(v){const r=v.getBoundingClientRect();return r.width>=160&&r.height>=100&&r.bottom>0&&r.right>0&&r.left<innerWidth&&r.top<innerHeight?r:null;}
 function hide(){if(host)host.style.display='none';selected=null;}
 function setup(){if(host?.isConnected)return;host=document.createElement('div');host.style.cssText='all:initial;position:fixed;z-index:2147483647;display:none;pointer-events:auto;';const root=host.attachShadow({mode:'closed'});button=document.createElement('button');button.type='button';button.title='Picture in picture — pop out video';button.setAttribute('aria-label',button.title);button.style.cssText='display:flex;align-items:center;gap:6px;background:#15151bea;color:white;border:1px solid #ffffff50;border-radius:8px;padding:8px 10px;font:600 12px system-ui;cursor:pointer;box-shadow:0 3px 10px #0005;';button.textContent='▣  Pop out';root.append(button);button.addEventListener('click',async e=>{e.stopPropagation();if(!e.isTrusted||!selected)return;const v=selected;try{if(document.pictureInPictureElement===v){await document.exitPictureInPicture();}else if(usable(v)){await v.requestPictureInPicture();}button.title='Picture in picture';}catch{button.title='Picture in picture is unavailable for this video or runtime';button.textContent='Unavailable';return;}button.textContent=document.pictureInPictureElement===v?'▣  Return':'▣  Pop out';});document.documentElement.append(host);}
 function update(){frame=0;if(!document.pictureInPictureEnabled||document.fullscreenElement||document.hidden){hide();return;}if(host&&host.matches(':hover')&&selected&&usable(selected))return;
 let best=null,bestArea=0,bounds=null;for(const v of document.querySelectorAll('video')){if(!usable(v))continue;const r=rect(v);if(!r||lastX<r.left||lastX>r.right||lastY<r.top||lastY>r.bottom)continue;const area=r.width*r.height;if(area>bestArea){best=v;bounds=r;bestArea=area;}}
 if(!best){hide();return;}setup();if(selected!==best)button.textContent=document.pictureInPictureElement===best?'▣  Return':'▣  Pop out';selected=best;host.style.left=Math.max(6,Math.min(innerWidth-115,bounds.right-105))+'px';host.style.top=Math.max(6,Math.min(innerHeight-42,bounds.top+12))+'px';host.style.display='block';
 }
 function schedule(){if(!frame)frame=requestAnimationFrame(update);}
 document.addEventListener('pointermove',e=>{lastX=e.clientX;lastY=e.clientY;schedule();},{passive:true});
 document.addEventListener('pointerleave',()=>{lastX=-1;lastY=-1;schedule();});
 document.addEventListener('loadedmetadata',schedule,true);document.addEventListener('play',schedule,true);document.addEventListener('enterpictureinpicture',()=>{if(button)button.textContent='▣  Return';schedule();},true);document.addEventListener('leavepictureinpicture',()=>{if(button)button.textContent='▣  Pop out';schedule();},true);
 document.addEventListener('visibilitychange',schedule);document.addEventListener('fullscreenchange',schedule);window.addEventListener('resize',schedule);window.addEventListener('scroll',schedule,true);
})();
