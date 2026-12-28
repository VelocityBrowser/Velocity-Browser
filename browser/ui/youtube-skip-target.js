// Read only, evaluated by WebView2 in a fresh isolated world. No code,
// DOM locations, event names or coordinates are supplied through website IPC.
(()=>{
 if(window.top!==window||document.hidden||!document.hasFocus()||
    location.protocol!=='https:'||!['www.youtube.com','youtube.com','m.youtube.com'].includes(location.hostname)||
    [...document.querySelectorAll('dialog[open],[role="dialog"][aria-modal="true"],ytd-enforcement-message-view-model,yt-enforcement-message-view-model')].some(n=>n.getClientRects().length&&n.checkVisibility({opacityProperty:true,visibilityProperty:true})))return null;
 const player=document.querySelector('#movie_player.ad-showing,#movie_player.ad-interrupting,.html5-video-player.ad-showing');
 if(!player)return null;
 const buttons=player.querySelectorAll('button.ytp-skip-ad-button,button.ytp-ad-skip-button,button.ytp-ad-skip-button-modern,button[data-testid="skip-ad-button"],.ytp-ad-skip-button-container button,.ytp-ad-skip-button-slot button');
 const bounds=player.getBoundingClientRect();
 for(const b of buttons){
  if(b.closest('a,form,[role="link"],[inert],[hidden],[aria-disabled="true"],:disabled')||
     !b.checkVisibility({opacityProperty:true,visibilityProperty:true})||getComputedStyle(b).pointerEvents==='none')continue;
  const name=(b.getAttribute('aria-label')||b.innerText||'').trim().replace(/\s+/g,' ');
  if(!/^skip( (this )?(ads?|advertisements?))?$/i.test(name))continue;
  const r=b.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
  if(r.width<24||r.width>360||r.height<16||r.height>120||x<0||x>=innerWidth||y<0||y>=innerHeight||
     x<bounds.left||x>bounds.right||y<bounds.top||y>bounds.bottom)continue;
  const top=document.elementFromPoint(x,y);
  if(top&&top.closest('button')===b&&top.closest('a,[role="link"]')===null)return [x,y];
 }
 return null;
})()
