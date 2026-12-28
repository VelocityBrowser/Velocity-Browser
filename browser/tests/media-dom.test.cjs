// Offline, isolated Edge test for the real DOM APIs used by WebView2.
// Run through media-guard on Windows, or directly with Chromium installed.
const fs=require('node:fs'),path=require('node:path'),os=require('node:os');
const {pathToFileURL}=require('node:url');
const {spawnSync}=require('node:child_process');
const assert=require('node:assert/strict');
const edge=['ProgramFiles(x86)','ProgramFiles','LOCALAPPDATA']
 .map(k=>process.env[k]&&path.join(process.env[k],'Microsoft','Edge','Application','msedge.exe'))
 .find(p=>p&&fs.existsSync(p));
const browser=edge||(process.platform!=='win32'&&process.env.CHROME_BIN);
if(!browser){console.log('Offline DOM test needs Microsoft Edge or CHROME_BIN.');return;}
const read=p=>fs.readFileSync(path.join(__dirname,'..',p),'utf8');
const dir=fs.mkdtempSync(path.join(os.tmpdir(),'velocity-dom-'));
try{
 const file=path.join(dir,'fixture.html');
 const fixture=`<!doctype html><html><head><meta charset="utf-8">
 <meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'">
 <style>
 ${read('bundled/velocity-web-themes/theme.css')}
 #page-header,#thread-bottom-container::after,#composer-background {background:black}
 #thread-bottom-container::after {content:"";display:block;height:4px}
 .stale {display:none}
 </style></head><body>
 <main><header id="page-header">Chat</header>
 <div id="thread-bottom-container"><div id="composer-background">Message</div></div></main>
 <div id="movie_player" class="ad-showing">
 <video class="stale"></video><video width="100" height="70" id="clip"></video>
 <div class="ytp-ad-module" aria-hidden="true">
 <button class="ytp-skip-ad-button" disabled><span>Skip</span></button>
 </div></div>
 <script>
 try{
  const check=(value,name)=>{if(!value)throw Error(name)};
  (function(location){${read('ui/chatgpt-theme.js')}\n})({hostname:'chatgpt.com'});
  const el=id=>document.getElementById(id);
  const color=(id,pseudo)=>getComputedStyle(el(id),pseudo).backgroundColor;
  const root=document.documentElement;
  for(const theme of ['frost','midnight','crimson','aurora']){
   root.dataset.velocityWebTheme=theme;
   const swatch=document.createElement('div');document.body.append(swatch);
   swatch.style.background='var(--vwt-panel)';
   const panel=getComputedStyle(swatch).backgroundColor;
   check(color('page-header')===panel,'header '+theme);
   check(color('thread-bottom-container','::after')===panel,'bottom fade '+theme);
   swatch.style.background='var(--vwt-raised)';
   check(color('composer-background')===getComputedStyle(swatch).backgroundColor,'composer '+theme);
   swatch.remove();
  }
  delete root.dataset.velocityWebTheme;
  check(color('page-header')==='rgb(0, 0, 0)','site opt-out');
  let now=0,clicks=0;
  const v=el('clip'),button=document.querySelector('button');
  for(const [k,value] of Object.entries({currentSrc:'blob:ad',currentTime:4,duration:30,paused:false,readyState:4,
   seekable:{length:1,start:()=>0,end:()=>30}}))Object.defineProperty(v,k,{value,writable:true});
  button.addEventListener('click',()=>++clicks);
  (function(location,Date){${read('ui/adblock.js')}\n})({hostname:'www.youtube.com'},{now:()=>now});
  window.__velocityAds(true,false,false,false,true);
  check(clicks===0&&v.playbackRate===15,'disabled button and 15x');
  button.disabled=false;window.__velocityAdsCheck();
  check(clicks===1&&v.playbackRate===1,'enabled control hit test');
  now=500;v.currentTime=4.5;window.__velocityAdsCheck();
  check(v.currentTime===29.95,'ignored click');
  window.__velocityAds(false,false,false,false,false);
  delete window.__velocityAds;
  el('movie_player').remove();
  const watch=document.createElement('div');watch.className='watch-video';document.body.append(watch);
  watch.append(v);
  const control=key=>{
   const b=document.createElement('button');b.dataset.uia=key;b.textContent=key;
   watch.append(b);b.onclick=()=>{pressed.push(key)};return b;
  };
  const pressed=[];
  control('player-skip-recap');control('player-next-episode');
  const intro=control('player-skip-intro');intro.disabled=true;
  (function(location){${read('ui/adblock.js')}\n})({hostname:'www.netflix.com',pathname:'/watch/123'});
  const setIntro=on=>window.__velocityAds(false,false,false,false,false,on);
  setIntro(true);check(!pressed.length,'netflix only enabled intro');
  intro.disabled=false;setIntro(false);check(!pressed.length,'netflix off');
  setIntro(true);setIntro(true);setIntro(false);
  check(pressed.join() === 'player-skip-intro','netflix skip exactly once');
  document.body.dataset.result='passed';
 }catch(e){document.body.dataset.result='failed '+e.message}
 </script></body></html>`;
 fs.writeFileSync(file,fixture);
 const result=spawnSync(browser,['--headless','--no-first-run','--no-default-browser-check',
  '--user-data-dir='+path.join(dir,'profile'),'--dump-dom',pathToFileURL(file).href],
  {encoding:'utf8',timeout:30000,windowsHide:true});
 if(result.error)throw result.error;
 assert.equal(result.status,0,result.stderr.slice(-500));
 assert.equal(result.stdout.match(/<body[^>]*data-result="([^"]+)"/)?.[1],'passed');
 console.log('Offline DOM passed: Edge/Chromium hit testing, ignored click, Netflix intro and four theme palettes.');
}finally{
 fs.rmSync(dir,{recursive:true,force:true,maxRetries:5,retryDelay:200});
}
