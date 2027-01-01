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
 <span class="ytp-ad-simple-ad-badge">Ad</span>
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
  const v=el('clip');
  for(const [k,value] of Object.entries({currentSrc:'blob:ad',currentTime:4,duration:30,paused:false,readyState:4,
   seekable:{length:1,start:()=>0,end:()=>30}}))Object.defineProperty(v,k,{value,writable:true});
  document.addEventListener('click',()=>++clicks);
  (function(location,Date){${read('ui/adblock.js')}\n})({hostname:'www.youtube.com'},{now:()=>now});
  window.__velocityAds(true,false,false,false,true);
  check(clicks===0&&v.playbackRate===15,'15x initial playback');
  const skip=document.querySelector('.ytp-skip-ad-button');
  const verify=()=>{return (function(location,document){return ${read('ui/youtube-skip-target.js').trim().replace(/^\/\/[^\n]*\n/gm,'')}
   })({hostname:'www.youtube.com',protocol:'https:'},{
    hidden:false,hasFocus:()=>true,querySelector:s=>document.querySelector(s),querySelectorAll:s=>document.querySelectorAll(s),
    elementFromPoint:(x,y)=>document.elementFromPoint(x,y)});};
  now=150;v.currentTime=6.25;window.__velocityAdsCheck();
  check(!verify()&&v.currentTime===6.25&&clicks===0,'disabled control');
  skip.disabled=false;
  const cover=document.createElement('div');cover.style.cssText='position:fixed;inset:0;z-index:99';document.body.append(cover);
  now=300;window.__velocityAdsCheck();check(!verify()&&clicks===0,'obscured control');
  cover.remove();check(verify()?.length===2,'isolated button hit test');
  let rateAtClick=0;
  skip.onclick=()=>{rateAtClick=v.playbackRate;skip.remove();el('movie_player').classList.remove('ad-showing');};
  now=450;window.__velocityAdsCheck();
  check(clicks===1&&rateAtClick===15&&v.currentTime===6.25,'button pressed during acceleration');
  check(v.playbackRate===1&&!v.muted&&!verify(),'restore content');
  now=1000;window.__velocityAdsCheck();check(clicks===1,'single press');
  window.__velocityAds(false,false,false,false,false);
  delete window.__velocityAds;
  {
   const expected='https://www.youtube.com/embed/Abc-123_456?playsinline=1&start=15';
   const watch='https://www.youtube.com/watch?v=Abc-123_456&t=15s';
   const navigations=[];
   const error=document.createElement('div');
   error.className='ytp-error-content-wrap';error.textContent='Video player configuration error. Error 153';
   el('movie_player').append(error);
   (function(location){
     (${read('ui/youtube-fallback.js')})(expected,watch);
   })({href:expected,replace:dest=>navigations.push(dest)});
   check(navigations.length===1&&navigations[0]===watch,'Error 153 return at 15s');
   console.log('Lite Error 153 recovery passed');
  }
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
 console.log('Offline DOM passed: Edge/Chromium 15x Skip press and overlay checks, Netflix intro and four theme palettes.');
// Run the shipped frame in an offline Edge window with a local stand-in for
// the native bridge. Exercise both frame heights and the real button handlers.
{
 const file=path.join(dir,'shell.html');
 const test=`<script>
 try{
  const check=(ok,id)=>{if(!ok)throw Error(id)};
  const d=id=>document.getElementById(id);
  const sent=[];
  window.ipc={postMessage:msg=>sent.push(JSON.parse(msg))};
  const link='https://open.spotify.com/';
  S={settings:{sidebar:true,easy:{compact:false},control:{}},tabs:[{id:1,url:'https://example.org/',title:'Page'}],active:1,sidebar_hidden:[],bookmarks:[],panel:'',sidebar_links:[{id:'spotify',url:link,title:'Spotify'}]};
  side();renderSpotify(null);
  d('spotify-launch').click();
  check(sent.some(m=>m.cmd==='sidebar_open'&&m.url===link),'Spotify launch');
  for(const compact of [false,true]){
   document.documentElement.dataset.compact=compact?'yes':'no';
   renderSpotify({open:true,host:'open.spotify.com'});
   const panel=d('spotify-panel').getBoundingClientRect(),strip=document.querySelector('.spotify-strip').getBoundingClientRect();
   check(panel.left===(compact?42:54),'rail '+panel.left);
   check(panel.top===(compact?72:91),'top '+panel.top);
   check(strip.height===44&&Math.abs(panel.width-Math.min(innerWidth-panel.left-16,Math.max(760,Math.min(960,innerWidth*.46))))<1,'width');
   check(Math.abs(d('surface').getBoundingClientRect().left-panel.left)<1,'website stays behind overlay');
   check(d('spotify-actions').getBoundingClientRect().right<=panel.right,'normal buttons fit');
   renderSpotify({open:true,wide:true});
   check(Math.abs(d('spotify-panel').getBoundingClientRect().right-innerWidth+16)<1,'expanded width');
   check(d('spotify-width').getAttribute('aria-pressed')==='true','restore control');
   check(d('spotify-actions').getBoundingClientRect().right<=d('spotify-panel').getBoundingClientRect().right,'expanded buttons fit');
   renderSpotify({open:false});
   check(d('spotify-panel').getBoundingClientRect().width===0,'hide');
  }
  renderSpotify({open:true,host:'accounts.spotify.com'});
  check(d('spotify-origin').textContent==='accounts.spotify.com','account origin');
  for(const b of d('spotify-actions').children)b.click();
  check(sent.filter(m=>m.cmd==='spotify').map(m=>m.action).join(',')==='back,reload,width,tab,hide,close','controls');
  renderTransport({url:'http://example.com/'},'');
  check(d('security').textContent.includes('Not secure'),'insecure address');
  renderTransport({url:'https://example.com/'},'');
  check(!d('security').classList.contains('http-warning'),'secure address');
  function checkSuggestions(){
   const field=d('address'),form=d('addressform'),list=d('omnibox'),oldTabs=S.tabs;
   S.tabs=[...oldTabs,...Array.from({length:6},(_,i)=>({id:i+2,title:'Result '+i,url:'https://example.org/'+i}))];
   field.focus();field.value='@tabs';field.dispatchEvent(new Event('input'));
   const a=form.getBoundingClientRect(),b=list.getBoundingClientRect(),style=getComputedStyle(form);
   check(Math.abs(a.left-b.left)<.1&&Math.abs(a.right-b.right)<.1&&Math.abs(b.top-a.bottom-6)<.1,'suggestions follow field');
   check(parseFloat(style.outlineWidth)+parseFloat(style.outlineOffset)<=0,'focus ring stays inside');
   check(list.querySelectorAll('.suggestion').length===6&&list.scrollHeight<=list.clientHeight+1,'six visible suggestions');
   const overlay=sent.filter(m=>m.cmd==='overlay').at(-1);
   check(overlay.rects.some(r=>r.radius===12&&r.bounds[0]===b.left&&r.bounds[2]===b.right),'rounded popup region');
   list.style.maxHeight='100px';
   field.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowUp'}));
   check(list.scrollTop>0&&field.getAttribute('aria-activedescendant')==='suggest-5','scroll to keyboard selection');
   field.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'}));
   check(list.classList.contains('hidden'),'escape closes results');
   field.blur();field.value='';S.tabs=oldTabs;
  }
  document.documentElement.dataset.frameStyle='frost';
  checkSuggestions();
  S.tabs[0].url=HOME;
  S.settings.easy={layout:{},docks:[[],[],[]],home_search:true,home_brand:true,home_mods:false,wallpaper:'none',dial_names:true};
  S.sidebar_links.push({id:'github',title:'GitHub',url:'https://github.com/'});
  S.speed_dials=[];
  const surface=d('surface'),drawStart=()=>surface.replaceChildren(home());
  const originalRedraw=redrawCurrent;
  redrawCurrent=drawStart;
  const find=selector=>surface.querySelector(selector);
  const press=name=>[...surface.querySelectorAll('.vd-bar button')].find(b=>b.textContent===name).click();
  drawStart();find('.vd-start').click();
  const point=(node,action,x,y)=>node.dispatchEvent(new PointerEvent('pointer'+action,{bubbles:true,clientX:x,clientY:y,pointerId:2}));
  const editor=find('.home-scene');editor.setPointerCapture=()=>{};
  const grip=find('[data-part=home_search] .vd-resize');
  point(grip,'down',300,150);point(editor,'move',380,170);point(editor,'up',380,170);
  check(studio.draft.layout.home_search[2]===125,'drag resize');
  press('+ Widgets');press('App docks');press('+  GitHub');
  check(find('.vd-dock .gh-round'),'round dock icon');
  const dock=find('[data-part=dock1]');
  const scene=find('.home-scene'),box=dock.getBoundingClientRect();
  scene.setPointerCapture=()=>{};
  dock.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,clientX:box.left+2,clientY:box.top+2,pointerId:3}));
  scene.dispatchEvent(new PointerEvent('pointermove',{clientX:240,clientY:220,pointerId:3}));
  check(dock.classList.contains('free'),'drag');
  press('Save');
  const saved=sent.filter(m=>m.cmd==='easy_setup').at(-1).easy;
  check(saved.layout.dock1[0]>0&&saved.docks[0][0]==='0-github','saved position');
  S.settings.easy=structuredClone(saved);drawStart();
  check(find('.vd-piece.free .gh-round'),'restore dock');
  find('.vd-start').click();press('Page');press('Reset positions');press('Cancel');
  check(find('.vd-piece.free .gh-round')&&S.settings.easy.layout.home_search[2]===125,'cancel');
  find('.vd-app').click();
  check(sent.at(-1).url==='https://github.com/','dock navigation');
  S.settings.easy.minimal=true;S.settings.easy.layout={};S.settings.easy.docks=[[],[],[]];
  renderTabs();
  for(const compact of [false,true]){
   document.documentElement.dataset.compact=compact?'yes':'no';
   side();drawStart();
   const rail=compact?54:64,top=compact?88:98;
   const area=surface.getBoundingClientRect();
   check(area.left===rail&&area.top===top,'permanent geometry '+area.left+' '+area.top);
   check(!d('sidebar').contains(d('tabs'))&&!d('flow-counter'),'no tab button');
   const row=d('flow-strip').getBoundingClientRect();
   const toolbar=document.querySelector('.toolbar').getBoundingClientRect();
   checkSuggestions();
   check(parseFloat(getComputedStyle(d('mini-downloads')).top)===top+6,'popup gap');
   check(row.top===0&&row.bottom===toolbar.top&&toolbar.bottom===top,'tabs above address bar');
   const tile=d('tabs').querySelector('.tab').getBoundingClientRect();
   const add=d('new').getBoundingClientRect();
   check(Math.abs((tile.left+add.right)/2-innerWidth/2)<6,'centred tabs '+tile.left+' '+add.right);
   check(document.elementFromPoint(tile.left+15,tile.top+12)?.closest('.tab'),'tab hit test');
   // Empty areas of the overlaid tab strip must behave like a caption,
   // without taking over real tabs or caption controls.
   window.velocityWindowFrame({custom:true,maximized:false,fullscreen:false});
   const tabList=d('tabs'),root=document.documentElement;
   const testPointer=(node,type,x,buttons)=>node.dispatchEvent(new PointerEvent(type,{bubbles:true,isPrimary:true,pointerId:41,button:0,buttons,screenX:x,screenY:25}));
   const testDrag=node=>{
    const before=sent.filter(m=>m.cmd==='window_drag').length;
    testPointer(node,'pointerdown',20,1);testPointer(node,'pointermove',22,1);
    check(sent.filter(m=>m.cmd==='window_drag').length===before,'drag threshold');
    testPointer(node,'pointermove',34,1);testPointer(node,'pointermove',45,1);testPointer(node,'pointerup',45,0);
    return sent.filter(m=>m.cmd==='window_drag').length-before;
   };
   for(const alignment of ['left','centre','right']){
    root.dataset.align=alignment;
    const bounds=tabList.getBoundingClientRect(),y=bounds.top+bounds.height/2;
    let blank=false;
    for(let x=bounds.left+5;x<bounds.right-5;x+=5){
     if(document.elementFromPoint(x,y)===tabList){blank=true;break;}
    }
    check(blank&&testDrag(tabList)===1,'drag blank strip '+alignment);
   }
   root.dataset.align='centre';
   check(testDrag(d('window-drag'))===1&&testDrag(d('flow-strip'))===1,'other titlebar surfaces');
   for(const node of [tabList.querySelector('.tab'),tabList.querySelector('.close'),d('new'),d('window-min'),d('window-max'),d('window-close'),d('brand'),d('address')]){
    check(node&&testDrag(node)===0,'interactive surface stays interactive');
   }
   const beforeMax=sent.filter(m=>m.cmd==='window_maximize').length;
   tabList.dispatchEvent(new MouseEvent('dblclick',{bubbles:true,button:0}));
   check(sent.filter(m=>m.cmd==='window_maximize').length===beforeMax+1,'blank strip double-click');
   window.velocityWindowFrame({custom:true,maximized:false,fullscreen:true});
   check(testDrag(tabList)===0,'fullscreen no caption drag');
   window.velocityWindowFrame({custom:false,maximized:false,fullscreen:false});
   check(testDrag(tabList)===0,'native frame no duplicate drag');
   for(const icon of d('sidebar').querySelectorAll('.sidebtn')){
    const rect=icon.getBoundingClientRect(),style=getComputedStyle(icon);
    check(Math.abs(rect.width-rect.height)<.1&&style.borderTopLeftRadius==='50%'&&style.borderTopWidth==='1px','round framed sidebar button '+icon.title);
   }
   const marker=getComputedStyle(d('tabs').querySelector('.tab.active'),'::before');
   check(marker.left===marker.right&&marker.bottom==='2px','inset active indicator');
   find('.vd-start').click();
   const page=find('.home-scene');page.setPointerCapture=()=>{};
   press('+ Widgets');
   const preview=find('.vd-sample[data-add=q_notes]');
   check(preview.querySelector('svg')&&!find('.vd-sample[data-add=q_clock]'),'widget previews');
   point(preview,'down',300,200);point(page,'move',285,330);
   check(page.classList.contains('moving')&&find('[data-part=q_notes].free textarea'),'drag real notes preview');
   point(page,'up',285,330);
   check(studio.draft.q_notes&&studio.draft.layout.q_notes[0]>0,'drop widget');
   const minus=find('[data-part=q_notes] .vd-minus');
   check(getComputedStyle(minus).pointerEvents==='auto'&&minus.textContent==='−','remove control');
   minus.click();
   check(!find('[data-part=q_notes]')&&!studio.draft.q_notes,'remove notes');
   press('+ Widgets');find('[data-add=q_tasks]').click();
   check(find('[data-part=q_tasks]')&&studio.draft.q_tasks,'click to add');
   const align=d('tab-alignment');
   const select=v=>{align.value=v;align.dispatchEvent(new Event('change'));};
   select('left');
   check(d('tabs').querySelector('.tab').getBoundingClientRect().left<80,'left tabs');
   select('right');
   check(d('new').getBoundingClientRect().right>innerWidth-175,'right tabs');
   press('Cancel');
   check(document.documentElement.dataset.align==='centre','cancel tab alignment');
   check(!find('.vd-minus')&&!find('.vd-resize')&&!find('[data-part=q_tasks]'),'cancel widget changes');
   const homeTool=d('sidebar').querySelector('[data-tool=home]');
   check(homeTool.draggable&&homeTool.getBoundingClientRect().height>=40&&!d('sidebar').querySelector('[aria-label="Sidebar tools"]'),'direct home');
   homeTool.click();check(sent.at(-1).cmd==='home','home shortcut');
   const apps=d('sidebar').querySelectorAll('[data-shortcut^="link:"]');
   check(apps.length>=2&&apps[0].getBoundingClientRect().height>=40,'large draggable dock');
   const dataTransfer=new DataTransfer();
   apps[0].dispatchEvent(new DragEvent('dragstart',{dataTransfer}));
   apps[1].dispatchEvent(new DragEvent('drop',{dataTransfer,clientY:apps[1].getBoundingClientRect().bottom-1}));
   check(sent.at(-1).cmd==='sidebar_move'&&sent.at(-1).after,'reorder dock');
   homeTool.dispatchEvent(new DragEvent('dragstart',{dataTransfer}));
   apps[0].dispatchEvent(new DragEvent('drop',{dataTransfer,clientY:apps[0].getBoundingClientRect().top+1}));
   check(sent.at(-1).id==='home'&&sent.at(-1).target==='link:spotify'&&!sent.at(-1).after,'drop Home before Spotify');
   S.sidebar_order=['home','link:spotify','history','link:github'];side();
   check(d('sidebar').querySelector('.sidebar-scroll').firstElementChild.dataset.tool==='home'&&
    d('spotify-launch').nextElementSibling.dataset.tool==='history','mixed tool order');
   S.sidebar_order=[];side();
   S.settings.easy.dock_hidden=true;flowLayout();
   check(surface.getBoundingClientRect().left===0,'collapsed rail');
   S.settings.easy.dock_hidden=false;flowLayout();
   check(find('.q-card time')&&!find('.hero')&&!find('.beancat-launch'),'clear start page');
   renderSpotify({open:true});
   const dockBox=d('spotify-panel').getBoundingClientRect();
   check(dockBox.left===rail&&dockBox.top===top,'minimal player');
   renderSpotify(null);
  }
  find(".vd-start").click();d("tab-alignment").value="right";d("tab-alignment").dispatchEvent(new Event("change"));press("Save");
  check(S.settings.easy.tab_alignment==="right"&&sent.at(-1).easy.tab_alignment==="right","save tab alignment");
  S.settings.easy.minimal_view={q_tasks:true,q_notes:true};
  drawStart();
  S.settings.easy.layout={q_clock:[400,200,100],q_notes:[400,200,100]};
  drawStart();
  arrangePieces(find('.home-scene'),S.settings.easy.layout,find('[data-part=q_notes]'));
  const clockRect=find('[data-part=q_clock]').getBoundingClientRect(),noteRect=find('[data-part=q_notes]').getBoundingClientRect();
  check(clockRect.right+11<=noteRect.left||noteRect.right+11<=clockRect.left||clockRect.bottom+11<=noteRect.top||noteRect.bottom+11<=clockRect.top,'widget collision');
  const entry=find('.q-card form input');
  entry.value='Check layout';entry.form.requestSubmit();
  check(find('.q-list span').textContent==='Check layout','task create');
  find('.q-list button').click();
  check(!find('.q-list span')&&find('.q-card textarea'),'task remove + notes');
  // Five layout presets are live drafts, not saved settings until Save.
  const originalEasy=structuredClone(S.settings.easy),sites=JSON.stringify(S.speed_dials),bookmarks=JSON.stringify(S.bookmarks);
  const presetSaves=()=>sent.filter(m=>m.cmd==='easy_setup').length;
  let priorSaves=presetSaves();
  find('.vd-start').click();
  for(const preset of startPresets){
   press('Presets');
   const tiles=[...surface.querySelectorAll('.vd-preset')];
   check(tiles.length===5&&tiles.every(b=>b.querySelector('.vd-preset-preview').childElementCount>0),'five illustrated presets');
   const tile=tiles.find(b=>b.dataset.preset===preset.id);check(tile,'preset '+preset.id);tile.click();
   const parts=[...surface.querySelectorAll('.vd-piece')].map(n=>n.dataset.part).sort();
   check(parts.join(',')===Object.keys(preset.layout).sort().join(','),'live '+preset.id+' layout');
   check(JSON.stringify(studio.draft.layout)===JSON.stringify(preset.layout),'preset anchors');
   check(studio.draft.wallpaper===originalEasy.wallpaper&&studio.draft.wallpaper_dim===originalEasy.wallpaper_dim&&studio.draft.tab_alignment===originalEasy.tab_alignment,'preserves wallpaper and alignment');
   check(presetSaves()===priorSaves,'preview not persisted');
   if(preset.id==='launchpad')check(studio.draft.docks[0].length===2&&find('[data-part=dock1] .vd-app'),'existing sites in dock');
  }
  press('Cancel');
  check(JSON.stringify(S.settings.easy)===JSON.stringify(originalEasy)&&presetSaves()===priorSaves,'cancel restores previous layout');
  find('.vd-start').click();press('Presets');find('[data-preset=workspace]').click();
  check(studio.draft.q_tasks&&studio.draft.q_notes,'workspace widgets');
  press('Save');
  check(S.settings.easy.minimal_view.q_tasks&&S.settings.easy.minimal_view.q_notes&&S.settings.easy.minimal_view.home_search,'preset persisted');
  check(sent.filter(m=>m.cmd==='easy_setup').at(-1).easy.layout.q_notes[0]===850,'saved preset positions');
  check(JSON.stringify(S.speed_dials)===sites&&JSON.stringify(S.bookmarks)===bookmarks,'saved websites untouched');
  S.settings.easy=originalEasy;drawStart();
  S.settings.easy.minimal=false;side();drawStart();
  check(d('tabs').parentElement.classList.contains('tabsbar')&&find('.hero'),'classic restored');
  find('.vd-start').click();press('Presets');find('[data-preset=focus]').click();
  check(find('[data-part=q_clock]')&&find('[data-part=home_search]')&&!find('[data-part=home_brand]'),'classic frame preview');
  press('Cancel');
  check(find('.hero'),'classic cancel');
  S.settings.easy.home_brand=false;S.settings.easy.home_search=true;S.settings.easy.docks=[[],[],[]];
  S.settings.easy.layout={home_search:[500,1000,125]};drawStart();
  const search=find('.home-search-input');search.focus();search.value='@tabs';search.dispatchEvent(new Event('input'));
  const barRect=search.form.getBoundingClientRect(),resultRect=find('.home-suggestions').getBoundingClientRect();
  check(Math.abs(barRect.left-resultRect.left)<1&&Math.abs(barRect.right-resultRect.right)<1,'scaled home search edges');
  check(resultRect.height>0&&resultRect.bottom<=barRect.top,'open above low widget');
  search.blur();
  redrawCurrent=originalRedraw;
  document.body.dataset.paneltest='passed';
 }catch(e){document.body.dataset.paneltest='failed '+e.message;}
 </script>`;
 const source=read('ui/index.html').replace('</body>',test+'</body>');
 fs.writeFileSync(file,source);
 const result=spawnSync(browser,['--headless','--no-first-run','--no-default-browser-check',
  '--user-data-dir='+path.join(dir,'shell-profile'),'--window-size=900,640','--dump-dom',pathToFileURL(file).href],
  {encoding:'utf8',timeout:30000,windowsHide:true,maxBuffer:4*1024*1024});
 if(result.error)throw result.error;
 assert.equal(result.status,0,result.stderr.slice(-400));
 assert.equal(result.stdout.match(/<body[^>]*data-paneltest="([^"]+)"/)?.[1],'passed');
 console.log('Velocity frame passed: search popup bounds, six suggestions, keyboard navigation, scaled home search, Spotify panel controls, window geometry, compact mode, HTTP indicator and start page editing, docks, drag, resize, save and cancel, centred tab line, gallery drop and minus controls, mixed sidebar reordering, widget collision and collapsed dock, five start-page presets, draft/save/cancel, minimal frame, widgets and classic restore.');
}
}finally{
 fs.rmSync(dir,{recursive:true,force:true,maxRetries:5,retryDelay:200});
}

// Exercise a countdown and enabled button during real accelerated playback.
// Generated silent colour sample (ffmpeg color=c=teal:s=32x32:r=2 -t 12 -g 4 -c:v libvpx).
// The page and its load barrier exist only on a temporary loopback port.
async function testPlayback(){
 const {spawn}=require('node:child_process'),{once}=require('node:events');
 const clip='GkXfo59ChoEBQveBAULygQRC84EIQoKEd2VibUKHgQJChYECGFOAZwEAAAAAAAVDEU2bdLpNu4tTq4QVSalmU6yBoU27i1OrhBZUrmtTrIHWTbuMU6uEElTDZ1OsggEjTbuMU6uEHFO7a1OsggTR7AEAAAAAAABZAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAVSalmsCrXsYMPQkBNgIxMYXZmNjEuNy4xMDNXQYxMYXZmNjEuNy4xMDNEiYhAx3AAAAAAABZUrmvIrgEAAAAAAAA/14EBc8WIlPcy7gIj0XicgQAitZyDdW5kiIEAhoVWX1ZQOIOBASPjg4QdzWUA4JCwgSC6gSCagQJVsIRVuYEBElTDZ/tzc59jwIBnyJlFo4dFTkNPREVSRIeMTGF2ZjYxLjcuMTAzc3PWY8CLY8WIlPcy7gIj0XhnyKFFo4dFTkNPREVSRIeUTGF2YzYxLjE5LjEwMSBsaWJ2cHhnyKFFo4hEVVJBVElPTkSHkzAwOjAwOjEyLjAwMDAwMDAwMAAfQ7Z1QXXngQCjvIEAAIDQAgCdASogACAAAEcIhYWIhYSIAgICdaoD+AIIISmecP77aJf/PTNeYP8nP/25H+3I/25H/7bCAKOVgQH0ALEBAAUQrAAYABhYL/QACHAAo5WBA+gAsQEABRCsABgAGFgv9AAIcACjlYEF3ACxAQAFEKwAGAAYWC/0AAhwAKO8gQfQgNACAJ0BKiAAIAAARwiFhYiFhIgCAgJ1qgP4AgghKZ5w/vtol/89M15g/yc//bkf7cj/bkf/tsIAo5WBCcQAsQEABRCsABgAGFgv9AAIcACjlYELuACxAQAFEKwAGAAYWC/0AAhwAKOVgQ2sALEBAAUQrAAYABhYL/QACHAAo7yBD6CA0AIAnQEqIAAgAABHCIWFiIWEiAICAnWqA/gCCCEpnnD++2iX/z0zXmD/Jz/9uR/tyP9uR/+2wgCjlYERlACxAQAFEKwAGAAYWC/0AAhwAKOVgROIALEBAAUQrAAYABhYL/QACHAAH0O2dUF254IVfKOVgQAAALEBAAUQrAAYABhYL/QACHAAo7yBAfSA0AIAnQEqIAAgAABHCIWFiIWEiAICAnWqA/gCCCEpnnD++2iX/z0zXmD/Jz/9uR/tyP9uR/+2wgCjlYED6ACxAQAFEKwAGAAYWC/0AAhwAKOVgQXcALEBAAUQrAAYABhYL/QACHAAo5WBB9AAsQEABRCsABgAGFgv9AAIcACjvIEJxIDQAgCdASogACAAAEcIhYWIhYSIAgICdaoD+AIIISmecP77aJf/PTNeYP8nP/25H+3I/25H/7bCAKOVgQu4ALEBAAUQrAAYABhYL/QACHAAo5WBDawAsQEABRCsABgAGFgv9AAIcACjlYEPoACxAQAFEKwAGAAYWC/0AAhwAKO8gRGUgNACAJ0BKiAAIAAARwiFhYiFhIgCAgJ1qgP4AgghKZ5w/vtol/89M15g/yc//bkf7cj/bkf/tsIAo5WBE4gAsQEABRCsABgAGFgv9AAIcAAfQ7Z1sueCKvijlYEAAACxAQAFEKwAGAAYWC/0AAhwAKOVgQH0ALEBAAUQrAAYABhYL/QACHAAHFO7a+27j7OBALeK94EB8YIBo/CBA7uQs4IH0LeK94EB8YIBo/CBhruRs4IPoLeL94EB8YIBo/CCAQm7kLOCF3C3iveBAfGCAx7wgRu7kLOCH0C3iveBAfGCAx7wgZ67kbOCJxC3i/eBAfGCAx7wggEh';
 const page=`<!doctype html><meta charset="utf-8">
 <meta http-equiv="Content-Security-Policy" content="default-src 'none'; media-src data:; img-src 'self'; connect-src 'self'; script-src 'unsafe-inline'">
 <body><div id="movie_player" class="html5-video-player ad-showing">
 <button class="ytp-skip-ad-button" disabled>Skip</button><video muted playsinline src="data:video/webm;base64,${clip}"></video>
 </div><img src="/hold" alt="">
 <script>
 (function(location){${read('ui/adblock.js')}\n})({hostname:'www.youtube.com'});
 const v=document.querySelector('video');
 let done=false,presses=0;
 const skip=document.querySelector('button');
 function finish(result){
  if(done)return;done=true;document.body.dataset.playback=result;
  fetch('/finish').catch(()=>{});
 }
 v.addEventListener('seeking',()=>finish('unexpected seek'));
 v.addEventListener('ended',()=>finish('missed button'));
 v.addEventListener('error',()=>finish('media error'));
 skip.onclick=()=>{
  if(skip.disabled||v.playbackRate!==15||v.currentTime>=v.duration||++presses!==1)return finish('wrong press');
  skip.remove();document.getElementById('movie_player').classList.remove('ad-showing');
  setTimeout(()=>finish(v.playbackRate===1&&presses===1?'passed':'restore failed'),200);
 };
 v.addEventListener('playing',()=>{
  window.__velocityAds(true,false,false,false,true);
  if(v.playbackRate!==15||presses)return finish('no acceleration');
  setTimeout(()=>{skip.disabled=false;},120);
 },{once:true});
 v.play().catch(()=>finish('playback unavailable'));
 setTimeout(()=>finish('no seek or end'),7000);
 </script>`;
 let barrier,done=false;
 const release=()=>{done=true;if(barrier&&!barrier.writableEnded)barrier.writeHead(204).end();};
 const server=require('node:http').createServer((req,res)=>{
  if(req.url==='/')return res.writeHead(200,{'Content-Type':'text/html'}).end(page);
  if(req.url==='/hold'&&!barrier){barrier=res;if(done)release();return;}
  if(req.url==='/finish')release();
  res.writeHead(204).end();
 });
 const profile=fs.mkdtempSync(path.join(os.tmpdir(),'velocity-playback-'));
 try{
  server.listen(0,'127.0.0.1');await once(server,'listening');
  const proc=spawn(browser,['--headless','--no-first-run','--no-default-browser-check',
   '--user-data-dir='+profile,'--dump-dom','http://127.0.0.1:'+server.address().port+'/'],
   {windowsHide:true,timeout:30000,stdio:['ignore','pipe','ignore']});
  let output='';proc.stdout.setEncoding('utf8').on('data',part=>output+=part);
  const [code]=await once(proc,'close');assert.equal(code,0);
  assert.equal(output.match(/<body[^>]*data-playback="([^"]+)"/)?.[1],'passed');
  console.log('Real video passed: Edge clicked the newly enabled Skip button once at 15x, without seeking, then restored normal speed.');
 }finally{
  release();server.close();server.closeAllConnections();
  fs.rmSync(profile,{recursive:true,force:true,maxRetries:5,retryDelay:200});
 }
}
testPlayback().catch(e=>{console.error(e);process.exitCode=1;});
