// node tests/media-guard.test.cjs
const assert=require('node:assert/strict');
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const script=fs.readFileSync(path.join(__dirname,'../ui/performance.js'),'utf8');
function guard(){
  const listeners={};const state={media:[],blocked:false};
  const window={__velocityMotion(){},RTCPeerConnection:class{}};
  const document={addEventListener(n,f){listeners[n]=f;},querySelector(){return state.blocked?{}:null;},querySelectorAll(){return state.media;}};
  const navigator={mediaSession:{playbackState:'none'}};
  vm.runInNewContext(script,{window,document,navigator});
  return {window,document,navigator,state,listeners,canSleep:window.__velocityCanSleep};
}
assert.equal(guard().canSleep(),true);
let g=guard();g.state.media=[{paused:false,ended:false}];assert.equal(g.canSleep(),false);
g=guard();g.listeners.input({isTrusted:true});assert.equal(g.canSleep(),false);
g=guard();new g.window.RTCPeerConnection();assert.equal(g.canSleep(),false);
g=guard();g.navigator.mediaSession.playbackState='playing';assert.equal(g.canSleep(),false);
g=guard();g.document.pictureInPictureElement={};assert.equal(g.canSleep(),false);
g=guard();g.state.blocked=true;assert.equal(g.canSleep(),false);
console.log('Media guard checks passed.');


// Fast ad controller: no document-wide observer; one timer; stall recovery.
const adsScript=fs.readFileSync(path.join(__dirname,'../ui/adblock.js'),'utf8');
function adsHarness(host,pathname='/watch',frame=false){
 const events={},winEvents={};let timerCount=0,tick=null,now=0,clicks=0,marker=false,skip=false,enforcement=false,limit=16,styles=[],skipNodes=null,hasVideo=true,externalNodes=[],namedNodes=[];
 const video={muted:false,playbackRate:1,paused:false,seeking:false,readyState:4,currentTime:0};
 let playback=1;
 Object.defineProperty(video,'playbackRate',{get:()=>playback,set:v=>{if(v>limit)throw Error('unsupported playback rate');playback=v;}});
 const adLabel={hidden:false,getAttribute:()=>null,getClientRects:()=>[1]};
 const skipButton={disabled:false,getClientRects:()=>[1],matches:s=>s.includes('ytp-skip-ad-button')||s.startsWith('button,'),click(){clicks++;}};
 const classes=new Set(['ad-showing']);
 const player={querySelectorAll:s=>s.includes('ytp-skip')?(skipNodes??(skip?[skipButton]:[])):s.startsWith('button')?namedNodes:[],querySelector:s=>s==='video'?(hasVideo?video:null):s.includes('ytp-skip')&&skip?skipButton:s.includes('video-ad-label')&&marker?adLabel:null,classList:{contains:s=>classes.has(s)}};
 const document={documentElement:null,head:null,querySelectorAll:s=>s.includes('ytp-skip')?externalNodes:[],addEventListener(n,f){events[n]=f;},createElement(){return {isConnected:false,remove(){this.isConnected=false;}};},querySelector(s){return s.includes('enforcement-message')&&enforcement?adLabel:s==='#movie_player'||s==='[data-a-target="video-player"]'?player:s.includes('video-ad-label')&&marker?adLabel:null;}};
 const window={addEventListener(n,f){winEvents[n]=f;}};window.top=frame?{}:window;
 vm.runInNewContext(adsScript,{window,document,location:{hostname:host,pathname},Date:{now:()=>now},setInterval(f){timerCount++;tick=f;return 1;},clearInterval(){timerCount--;tick=null;}});
 return {window,document,events,winEvents,video,classes,player,adLabel,styles,mark(v){marker=v;},enforce(v){enforcement=v;},limit(v){limit=v;},root(){document.documentElement={append(s){s.isConnected=true;styles.push(s);}};},timers(){return timerCount;},advance(ms){now+=ms;tick?.();},enableSkip(){skip=true;},setSkipNodes(nodes){skipNodes=nodes;},setExternalNodes(nodes){externalNodes=nodes;},setNamedNodes(nodes){namedNodes=nodes;},hasVideo(v){hasVideo=v;},skipButton,clicks:()=>clicks};
}
let a=adsHarness('www.youtube.com');
a.window.__velocityAds(true,false);assert.equal(a.timers(),0);
a.root();a.events.DOMContentLoaded();assert.equal(a.timers(),1);assert.equal(a.video.playbackRate,15);
a.window.__velocityAds(true,false);assert.equal(a.timers(),1);
// A progressing ad stays at 15x, even if a site resets the playback rate.
a.video.currentTime=4;a.advance(300);assert.equal(a.video.playbackRate,15);
a.video.playbackRate=1;a.advance(150);assert.equal(a.video.playbackRate,15);
// Stall ladder falls back smoothly to ordinary playback.
for(const n of [8,4,2,1]){a.advance(1500);assert.equal(a.video.playbackRate,n);}
a.classes.clear();a.advance(150);assert.equal(a.video.muted,false);
a.classes.add('ad-showing');a.video.playbackRate=1.25;a.events['yt-navigate-finish']();assert.equal(a.video.playbackRate,15);
a.enableSkip();a.advance(150);a.advance(150);assert.equal(a.clicks(),1);
a.window.__velocityAds(false,false);assert.equal(a.timers(),0);assert.equal(a.video.playbackRate,1.25);
a=adsHarness('www.youtube.com');a.root();a.window.__velocityAds(true,false,false,true);
assert(!a.styles[0].textContent.includes('ytp-ad-overlay-container'));
assert.equal(a.video.playbackRate,15);
a.enforce(true);a.advance(150);assert.equal(a.video.playbackRate,1);assert.equal(a.video.muted,false);
a.enableSkip();a.advance(150);assert.equal(a.clicks(),0);
a.window.__velocityAds(false,false,false,false);assert.equal(a.timers(),0);assert(!a.styles[0].isConnected);
a.enforce(false);a.window.__velocityAds(true,false,false,true);assert.equal(a.timers(),1);assert.equal(a.clicks(),1);
a.window.__velocityAds(false,false,false,false);
a=adsHarness('www.twitch.tv');a.root();a.window.__velocityAds(false,true,true);assert.equal(a.video.playbackRate,1);
a.mark(true);a.advance(150);assert.equal(a.video.playbackRate,15);
a.adLabel.hidden=true;a.advance(150);assert.equal(a.video.playbackRate,1);assert.equal(a.video.muted,false);
a.adLabel.hidden=false;a.mark(false);a.advance(150);assert.equal(a.video.playbackRate,1);
assert(a.styles[0].textContent.includes('display-ad'));assert(!a.styles[0].textContent.includes('video-ad-label'));
a.window.__velocityAds(false,false,true);assert.equal(a.timers(),0);assert(a.styles[0].isConnected);
a.window.__velocityAds(false,false,false);assert(!a.styles[0].isConnected);
a=adsHarness('www.twitch.tv');a.root();a.limit(8);a.mark(true);a.window.__velocityAds(false,true,false);assert.equal(a.video.playbackRate,8);
a.mark(false);a.advance(150);assert.equal(a.video.playbackRate,1);
// Test the actual Skip control independently of ad playback.
function adClip(host='www.youtube.com',frame=false){
 const h=adsHarness(host,frame?'/embed/example':'/watch',frame);
 h.root();
 Object.assign(h.video,{currentSrc:'blob:ad',duration:30,currentTime:4,getClientRects:()=>[1],
  seekable:{length:1,start:()=>0,end:()=>30}});
 h.player.contains=n=>n===h.video;
 const orig=h.player.querySelectorAll;
 h.player.querySelectorAll=selector=>selector.includes('ytp-ad-simple-ad-badge')?[h.adLabel]:
  selector==='video'?[h.video]:orig(selector);
 return h;
}
for(const accel of [false,true]){
 const h=adClip();h.video.playbackRate=1.25;h.skipButton.disabled=true;h.enableSkip();
 h.window.__velocityAds(accel,false,false,false,true);
 h.video.currentTime=6.25;h.advance(150);
 assert.equal(h.video.currentTime,6.25);assert.equal(h.clicks(),0);
 assert.equal(h.video.playbackRate,accel?15:1.25);
 const click=h.skipButton.click;
 h.skipButton.click=()=>{assert.equal(h.video.playbackRate,accel?15:1.25);click();h.classes.clear();h.setSkipNodes([]);};
 h.skipButton.disabled=false;h.advance(150);assert.equal(h.clicks(),1);
 assert.equal(h.video.currentTime,6.25);assert.equal(h.video.playbackRate,1.25);assert.equal(h.video.muted,false);
 h.advance(900);assert.equal(h.clicks(),1);assert.equal(h.window.__velocityAdsCheck(),'waiting');
 h.window.__velocityAds(false,false,false,false,false);assert.equal(h.timers(),0);
}
for(const change of [h=>h.video.paused=true,h=>h.video.ended=true,h=>h.video.error={code:3},
 h=>h.video.seeking=true,h=>h.video.duration=Infinity,h=>h.video.seekable.end=()=>5,
 h=>h.hasVideo(false),h=>h.classes.clear(),h=>h.video.currentSrc='blob:replacement']){
 const h=adClip();h.window.__velocityAds(true,false,false,false,true);
 change(h);h.enableSkip();h.advance(150);assert.equal(h.clicks(),1,String(change));assert.equal(h.video.currentTime,4);
}
for(const change of [h=>h.enforce(true),h=>h.skipButton.disabled=true,h=>h.skipButton.hidden=true,
 h=>h.skipButton.isConnected=false,h=>h.skipButton.closest=()=>({}),
 h=>h.skipButton.getAttribute=k=>k==='aria-disabled'?'true':null,
 h=>h.window.getComputedStyle=()=>({visibility:'hidden'}),
 h=>{h.window.innerWidth=600;h.window.innerHeight=300;
  h.skipButton.getBoundingClientRect=()=>({left:400,top:180,width:120,height:32});
  h.document.elementFromPoint=()=>({});}]){
 const h=adClip();change(h);h.enableSkip();h.window.__velocityAds(true,false,false,false,true);
 h.advance(500);assert.equal(h.clicks(),0,String(change));assert.equal(h.window.__velocitySkipPending(),false);
}
{
 const h=adClip();h.enableSkip();h.window.__velocityAds(true,false,false,false,true);
 assert.equal(h.clicks(),1);h.advance(100);assert.equal(h.clicks(),1);h.advance(500);
 assert.equal(h.clicks(),2);h.advance(500);assert.equal(h.window.__velocitySkipPending(),true);
 assert.equal(h.window.__velocitySkipPending(),false);h.advance(1500);
 assert.equal(h.window.__velocitySkipPending(),true);h.advance(1500);
 assert.equal(h.window.__velocitySkipPending(),false);assert.equal(h.clicks(),2);
 h.setSkipNodes([]);h.advance(150);h.setSkipNodes([h.skipButton]);h.advance(150);
 assert.equal(h.clicks(),3);h.window.__velocityAds(true,false,false,false,false);h.advance(2000);
 assert.equal(h.window.__velocitySkipPending(),false);assert.equal(h.clicks(),3);
}
{
 const h=adClip();h.enableSkip();h.window.__velocityAds(true,false,false,false,false);
 h.video.currentTime=5;h.advance(150);assert.equal(h.video.currentTime,5);assert.equal(h.video.playbackRate,15);
 assert.equal(h.window.__velocityAdsCheck(),'off');assert.equal(h.clicks(),0);
}
{
 const h=adClip();h.classes.clear();h.window.__velocityAds(true,false,false,false,true);
 h.classes.add('ad-showing');h.advance(150);
 assert.equal(h.video.playbackRate,1);
 h.enableSkip();h.advance(150);assert.equal(h.clicks(),1);
}
{
 const h=adClip();let wrong=0;
 const button={...h.skipButton,matches:s=>s.startsWith('button'),textContent:'Skip ad'};
 h.setNamedNodes([{...button,textContent:'Skip navigation',click(){wrong++;}},button]);
 h.window.__velocityAds(false,false,false,false,true);
 assert.equal(h.clicks(),1);assert.equal(wrong,0);
}
assert(!/\.currentTime\s*=[^=]/.test(adsScript));
console.log('Enabled Skip click at 15x, independent controls, end-of-ad, no seeking and bounded retries passed.');
console.log('15x video ad detection, skip, stall recovery, independent blocking and ordinary playback restoration passed.');
{
 const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
 const rust=fs.readFileSync(path.join(__dirname,'../src/main.rs'),'utf8');
 assert(html.includes("toggle('Auto-skip YouTube ads',st.control,'youtube_skip');adSkipCheckRow(g)"));
 assert(html.includes("row(g,'Auto-skip YouTube ads',st.control,'youtube_skip');adSkipCheckRow(g)"));
 assert(rust.includes('media_controls(&self.disk.settings,&url)'));
 assert(rust.includes('window.__velocityAdsCheck ? window.__velocityAdsCheck()'));
 // Check the native privacy button sends only a request ID, never site data.
 // Isolate the two small diagnostic functions (the next declaration may be a const).
 const end=html.indexOf(';};',html.indexOf('window.velocityAdSkipResult='))+3;
 const source=html.slice(html.indexOf('let adSkipRequest=0;'),end);
 const nodes=[],calls=[],window={},panel={append(...items){nodes.push(...items);}};
 const context=vm.createContext({window,URL,active:()=>({url:'https://www.youtube.com/watch?v=test'}),el:()=>({setAttribute(){},textContent:''}),btn:(label,action)=>({label,action}),send:(cmd,data)=>calls.push({cmd,...data}),$:()=>nodes[1]});
 vm.runInContext(source,context);
 vm.runInContext('adSkipCheckRow(this.panel)',Object.assign(context,{panel}));
 assert.equal(nodes[0].label,'Check auto-skip');nodes[0].action();
 assert.equal(calls[0].cmd,'ad_skip_check');assert.equal(calls[0].request,1);
 window.velocityAdSkipResult(1,'countdown');assert(nodes[1].textContent.includes('Waiting for Skip'));
 window.velocityAdSkipResult(1,'pressed');assert(nodes[1].textContent.includes('Pressed Skip'));
}


{
const pip=fs.readFileSync(path.join(__dirname,'../ui/picture-in-picture.js'),'utf8');
new Function("class Video{constructor(){this.isConnected=true;this.readyState=4;this.videoWidth=640;this.disablePictureInPicture=false;this.calls=0;}getBoundingClientRect(){return {width:640,height:360,left:10,top:10,right:650,bottom:370}}requestPictureInPicture(){this.calls++;document.pictureInPictureElement=this;return Promise.resolve({});}}\nconst video=new Video(),events={},winEvents={};let pending=null,createdButton=null;const document={pictureInPictureEnabled:true,fullscreenElement:null,hidden:false,pictureInPictureElement:null,querySelectorAll:()=>[video],addEventListener:(k,f)=>events[k]=f,documentElement:{append(n){n.isConnected=true}},createElement(tag){const n={style:{},isConnected:false,events:{},attachShadow(){return {append(){}}},matches:()=>false,setAttribute(){},addEventListener(k,f){this.events[k]=f;}};if(tag==='button')createdButton=n;return n;},exitPictureInPicture(){this.pictureInPictureElement=null;return Promise.resolve();}};const window={addEventListener:(k,f)=>winEvents[k]=f};window.top=window;const HTMLVideoElement=Video,innerWidth=1000,innerHeight=700,requestAnimationFrame=f=>(pending=f,1);"+pip+"events.pointermove({clientX:320,clientY:180});pending();if(!createdButton)throw Error('no pop out button');createdButton.events.click({isTrusted:false,stopPropagation(){}});if(video.calls)throw Error('untrusted click');createdButton.events.click({isTrusted:true,stopPropagation(){}});if(video.calls!==1||document.pictureInPictureElement!==video)throw Error('native pop out not requested');createdButton.events.click({isTrusted:true,stopPropagation(){}});if(document.pictureInPictureElement)throw Error('did not return video');")();
console.log('Video pop-out click checks passed.');
}

// UI calls open only on installed, enabled extensions with a declared page.
{
 const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
 const code=html.slice(html.indexOf('function extensionIcon('),html.indexOf('function openQuick(',html.indexOf('function refreshPinned(')));
 class Item{
  constructor(tag,cls='',label=''){this.tag=tag;this.cls=cls;this.label=label;this.children=[];this.style={};const classes=new Set(cls.split(' '));this.classList={toggle(k,v){if(v)classes.add(k);else classes.delete(k);},contains:k=>classes.has(k),add:k=>classes.add(k),remove:k=>classes.delete(k)};this.attrs={};this.offsetWidth=350;}
  append(...nodes){this.children.push(...nodes);}
  replaceChildren(...nodes){this.children=nodes;}
  setAttribute(k,v){this.attrs[k]=v;}
  getBoundingClientRect(){return {right:1150,bottom:76};}
 }
 const calls=[],pinned=new Item('div'),menu=new Item('aside','extension-flyout hidden'),puzzle=new Item('button'),S={extension_pins:['test'],extensions:[{id:'test',name:'Test',enabled:true}],extension_manifests:{test:{popup:'popup.html',options:'options.html',version:'1',permissions:[]}}};
 const ctx=vm.createContext({S,window:{},innerWidth:1200,svg:n=>n,hideBox(){},closeDownloads(){},reportOverlay(){},active:()=>({url:"https://chromewebstore.google.com/detail/test/abcdefghijklmnopabcdefghijklmnop"}),page:(a,b)=>[new Item("section","",a)],closeEasy(){},closeMainMenu(){},$:id=>({'extension-menu':menu,'extension':puzzle,'pinned-extensions':pinned}[id]),el:(...a)=>new Item(...a),btn:(label,action,cls)=>Object.assign(new Item('button',cls,label),{action}),send:(cmd,data)=>calls.push({cmd,...data})});
 vm.runInContext(code,ctx);
 assert(!/\.toolbar[^{}]*#extension[^{}]*\{display:none!important\}/.test(html));
 assert(html.includes("$('extension').onclick=toggleExtensionMenu;"));
 assert(html.includes("menuItem('Extensions',openExtensionManager)"));
 ctx.openExtensionManager();assert.equal(calls.pop().cmd,'extension_manager');
 ctx.refreshPinned();pinned.children[0].action();
 assert.deepEqual(JSON.parse(JSON.stringify(calls.pop())),{cmd:'extension_open',id:'test',options:false,anchor:50});
 // The puzzle opens a compact flyout without navigating, and pin/open actions
 // use the installed extension and its toolbar anchor.
 ctx.toggleExtensionMenu();assert(!menu.classList.contains('hidden'));assert.equal(puzzle.attrs['aria-expanded'],'true');assert(!calls.length);
 const menuRow=menu.children.find(n=>n.cls==='extension-menu-row');
 menuRow.children[1].action();assert.equal(calls.pop().cmd,'extension_pin');
 menuRow.children[0].action();assert(menu.classList.contains('hidden'));
 assert.deepEqual(JSON.parse(JSON.stringify(calls.pop())),{cmd:'extension_open',id:'test',options:false,anchor:50});
 S.extension_popup='test';ctx.refreshPinned();pinned.children[0].action();assert.equal(calls.pop().cmd,'extension_close');
 S.extension_popup=null;
 S.extension_manifests.test.icon='data:image/png;base64,AAAA';ctx.refreshPinned();assert.equal(pinned.children[0].children[0].children[0].tag,'img');
 S.extension_manifests.test.icon='data:image/svg+xml;base64,AAAA';ctx.refreshPinned();assert.equal(pinned.children[0].children[0].children.length,0);
 S.extensions[0].enabled=false;ctx.refreshPinned();pinned.children[0].action();
 assert.deepEqual(JSON.parse(JSON.stringify(calls.pop())),{cmd:'extension_manager'});
 // All management stays in the flyout, including actions on disabled extensions.
 ctx.window.velocityOpenExtensions();
 let row=menu.children.find(n=>n.cls==='extension-menu-row');
 row.children[2].action();
 let actions=menu.children.find(n=>n.cls==='extension-row-actions');
 actions.children.find(n=>n.label==='Enable').action();
 assert.equal(calls.pop().cmd,'extension_enable');
 S.extensions[0].enabled=true;ctx.drawExtensionMenu();
 actions=menu.children.find(n=>n.cls==='extension-row-actions');
 actions.children.find(n=>n.label==='Options').action();
 assert.deepEqual(JSON.parse(JSON.stringify(calls.pop())),{cmd:'extension_open',id:'test',options:true,anchor:50});
 ctx.window.velocityOpenExtensions();
 row=menu.children.find(n=>n.cls==='extension-menu-row');row.children[2].action();
 actions=menu.children.find(n=>n.cls==='extension-row-actions');actions.children.find(n=>n.label==='Remove').action();
 assert(!calls.length);actions=menu.children.find(n=>n.cls==='extension-row-actions');
 actions.children.find(n=>n.label==='Remove').action();assert.equal(calls.pop().cmd,'extension_remove');
 // The automatic Store route downloads on the current tab, then offers a
 // compact permission review with no technical paths or silent installs.
 assert(!html.includes('function extensionsPage('));
 S.extension_activity='downloading';S.extension_busy=true;
 ctx.drawExtensionMenu();
 assert(menu.children.some(n=>n.label==='Downloading extension…'));
 assert(!calls.length);
 S.extension_busy=false;S.extension_activity='review';
 S.extension_pending={name:'Test',version:'1',path:'managed/private-folder',permissions:['permissions: tabs','Content script: <all_urls>']};
 ctx.drawExtensionMenu();
 const pane=menu.children.find(n=>n.cls==='extension-review');
 assert(pane.children.some(n=>n.cls==='extension-permissions'));
 assert(JSON.stringify(pane).includes('Read information about your open tabs'));
 assert(JSON.stringify(pane).includes('Read and change data on websites'));
 assert(!JSON.stringify(pane).includes('managed/private-folder'));
 assert(!calls.length);
 const buttons=pane.children.find(n=>n.cls==='extension-buttons');
 buttons.children.find(n=>n.label==='Add extension').action();
 assert.equal(calls.pop().cmd,'extension_install');
 buttons.children.find(n=>n.label==='Cancel').action();
 assert.equal(calls.pop().cmd,'extension_cancel');
 S.extension_pending=null;S.extension_activity='';ctx.drawExtensionMenu();
 assert(menu.children.find(n=>n.cls==='extension-flyout-footer').children.every(n=>n.label!=='Manage extensions'));
 console.log('Extension flyout management, anchored popups, pins, in-place install progress and permission review passed.');
}


// Native Store edition exposes update actions without the GitHub release object.
// The standalone edition must retain its existing controls.
{
 const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
 const start=html.indexOf('function updateDetails('),end=html.indexOf('function about()',start);
 assert(start>=0&&end>start);
 class Node{
  constructor(tag='div',cls='',label=''){this.tag=tag;this.cls=cls;this.label=label;this.children=[];this.attrs={};const classes=new Set(cls.split(' '));this.classList={contains:k=>classes.has(k),add:k=>classes.add(k),remove:k=>classes.delete(k),toggle(k,v){if(v)classes.add(k);else classes.delete(k);}};}
  append(...nodes){this.children.push(...nodes);}
  replaceChildren(...nodes){this.children=nodes;}
  setAttribute(k,v){this.attrs[k]=v;}
 }
 const menu=new Node('div','hidden'),easy=new Node('div','hidden'),badge=new Node('button','hidden'),calls=[];
 const state={update:{store_managed:true,store_available:false,busy:false,version:'0.1.36',status:'You are up to date.'},settings:{auto_updates:true},panel:'settings'};
 const context=vm.createContext({
  S:state,quickMode:'',promptedUpdate:'',el:(...args)=>new Node(...args),btn:(label,action,cls)=>Object.assign(new Node('button',cls,label),{action}),
  $:id=>({'update-button':badge,easy,menu}[id]),
  send:(cmd,data)=>calls.push({cmd,data}),closeEasy:()=>easy.classList.add('hidden'),closeMainMenu(){},hideBox(){},reportOverlay(){}
 });
 vm.runInContext(html.slice(start,end),context);
 const all=n=>[n,...n.children.flatMap(all)],find=(node,label)=>all(node).find(n=>n.label===label);
 let pane=new Node();
 context.updateDetails(pane,true);
 assert(find(pane,'Check for updates'));
 assert(!find(pane,'Update now'));
 find(pane,'Check for updates').action();
 assert.equal(calls.pop().cmd,'update_check');
 context.refreshUpdate();assert(badge.classList.contains('hidden'));
 state.update.store_available=true;state.update.status='An update is available from Microsoft Store.';
 context.refreshUpdate();assert(!badge.classList.contains('hidden'));assert(!easy.classList.contains('hidden'));
 const update=find(easy,'Update now');assert(update&&!update.disabled);update.action();assert.equal(calls.pop().cmd,'update_install');
 state.update.busy=true;context.refreshUpdate();assert(find(easy,'Update now').disabled);assert(find(easy,'Check for updates').disabled);
 state.update.busy=false;state.update.store_available=false;state.update.status='You are up to date.';
 context.refreshUpdate();assert(badge.classList.contains('hidden'));assert(!find(easy,'Update now'));assert(find(easy,'Check for updates'));
 state.update={store_managed:false,version:'0.1.36',repo:'VelocityBrowser/Velocity-Browser',busy:false};
 pane=new Node();context.updateDetails(pane,true);assert(!find(pane,'Automatic updates'));assert(find(pane,'Check for updates'));assert(!find(pane,'Update now'));
 state.update.release={version:'0.2.66',public_version:'0.1.38',direct:true,notes:'Test'};
 pane=new Node();context.updateDetails(pane,true);
 assert(!find(pane,'Automatic updates'));assert(!find(pane,'Restart to update'));assert(!find(pane,'Download update'));
 const release=find(pane,'View official release');assert(release&&!release.disabled);release.action();
 const nav=calls.pop();assert.equal(nav.cmd,'navigate');assert.equal(nav.data.text,'https://github.com/VelocityBrowser/Velocity-Browser/releases/tag/v0.2.66');
 state.update.signed=true;state.update.staged=true;
 pane=new Node();context.updateDetails(pane,true);assert(find(pane,'Automatic updates'));assert(find(pane,'Restart to update'));assert(!find(pane,'View official release'));
 console.log('Microsoft Store update controls, notification, busy state and standalone separation passed.');
}

{
 const dir=path.join(__dirname,'../bundled/velocity-web-themes');
 const manifest=JSON.parse(fs.readFileSync(path.join(dir,'manifest.json'),'utf8'));
 assert.equal(manifest.name,'Velocity – Web Themes');
 assert.deepEqual(manifest.permissions,['storage']);
 assert.equal(manifest.content_scripts[0].all_frames,false);
 assert.deepEqual(manifest.content_scripts[0].matches,['http://*/*','https://*/*']);
 for(const f of [...Object.values(manifest.icons),manifest.action.default_popup,...manifest.content_scripts[0].css,...manifest.content_scripts[0].js])assert(fs.existsSync(path.join(dir,f)));
 for(const f of ['settings.js','theme.js','popup.js'])new vm.Script(fs.readFileSync(path.join(dir,f),'utf8'));
 const theme=fs.readFileSync(path.join(dir,'theme.js'),'utf8');
 assert(theme.includes('#movie_player'));assert(theme.includes('[data-a-target="video-player"]'));
 const rust=fs.readFileSync(path.join(__dirname,'../src/main.rs'),'utf8');
 assert(rust.includes('bundled_web_themes_id: Option<String>'));
 assert(rust.includes('self.disk.bundled_web_themes_id.is_none()'));
 assert(rust.includes('bundled_extensions::prepare(&self.dir)'));
 assert(rust.includes('self.disk.bundled_web_themes_id.as_deref()==Some(id)'));
 console.log('Bundled web themes package and profile installation wiring passed.');
}

{
 const js=fs.readFileSync(path.join(__dirname,'../ui/chatgpt-theme.js'),'utf8');
 assert(fs.readFileSync(path.join(__dirname,'../src/main.rs'),'utf8').includes('include_str!("../ui/chatgpt-theme.js")'));
 for(const hostname of ['chatgpt.com','chat.openai.com','chatgpt.com.example.org','example.com']){
  const document={adoptedStyleSheets:[]},window={};window.top=window;
  vm.runInNewContext(js,{document,window,location:{hostname},CSSStyleSheet:class{replaceSync(css){this.css=css;}}});
  if(hostname==='chatgpt.com'||hostname==='chat.openai.com'){
   const css=document.adoptedStyleSheets[0].css;
   for(const token of ['html[data-velocity-web-theme]','forced-colors: none','#page-header','#thread-bottom-container','::after','--vwt-panel','--vwt-raised'])assert(css.includes(token));
  }else assert.equal(document.adoptedStyleSheets.length,0);
 }
 console.log('ChatGPT theme scoping passed.');
}
for(const host of ['www.youtube.com','www.youtube-nocookie.com']){
 const embed=adClip(host,true);
 embed.root();embed.enableSkip();embed.window.__velocityAds(false,false,false,false,true,false);
 embed.video.currentTime=4.3;embed.advance(300);assert.equal(embed.video.currentTime,4.3);assert.equal(embed.clicks(),1);assert.equal(embed.timers(),1);
 embed.window.__velocityAds(false,false,false,false,false,true);assert.equal(embed.timers(),0);
 assert.equal(adsHarness(host,'/watch',true).window.__velocityAds,undefined);
}
{
 const n=adsHarness('www.netflix.com','/watch/123');
 const toggle=on=>n.window.__velocityAds(true,false,false,false,true,on);
 n.video.getClientRects=()=>[1];
 n.document.querySelector=()=>n.video;
 let kind='player-skip-recap';
 n.document.querySelectorAll=s=>s.includes('[data-uia="'+kind+'"]')?[n.skipButton]:[];
 toggle(false);assert.equal(n.timers(),0);toggle(true);toggle(true);assert.equal(n.timers(),1);
 n.advance(1300);kind='player-next-episode';n.advance(1300);assert.equal(n.clicks(),0);
 kind='player-skip-intro';n.skipButton.disabled=true;n.advance(650);assert.equal(n.clicks(),0);
 n.skipButton.disabled=false;n.video.paused=true;n.advance(650);assert.equal(n.clicks(),0);
 n.video.paused=false;n.advance(650);n.advance(650);assert.equal(n.clicks(),1);
 for(let i=0;i<6;i++)n.advance(1300);
 assert.equal(n.clicks(),3);assert.equal(n.video.playbackRate,1);assert.equal(n.video.muted,false);
 toggle(false);assert.equal(n.timers(),0);
 assert.equal(adsHarness('www.netflix.com.example.org','/watch/123').window.__velocityAds,undefined);
 const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
 assert.equal(html.split("'netflix_intro_skip'").length-1,5);
 console.log('Netflix intro-only controls, separate preferences and YouTube embeds passed.');
}
if(process.platform==='win32'||process.env.CHROME_BIN)require('./media-dom.test.cjs');

{
 const probe=fs.readFileSync(path.join(__dirname,'../ui/youtube-position.js'),'utf8');
 const video={paused:true,readyState:4,currentTime:47.87,duration:220};
 const player={querySelector:()=>video,matches:()=>false};
 const page=guard(),location={pathname:'/watch',search:'?v=Abc-123_456'};
 page.document.hidden=true;
 page.document.querySelector=s=>s==='#movie_player'?player:null;
 page.state.media=[video];
 const position=(auto=true)=>vm.runInNewContext('('+probe+')('+auto+')',{...page,location,URLSearchParams});
 assert.equal(position(),47);
 page.document.hidden=false;
 assert.equal(position(),-1);assert.equal(position(false),47);
 page.document.hidden=true;
 for(const [key,val] of Object.entries({paused:false,readyState:0,currentTime:NaN,duration:Infinity,seeking:true,ended:true,srcObject:{}})){
   const old=video[key]; video[key]=val;
   assert.equal(position(),-1,key);
   if(key==='paused')assert.equal(position(false),47);
   video[key]=old;
 }
 player.matches=()=>true;assert.equal(position(),-1);assert.equal(position(false),-1);
 player.matches=()=>false;
 page.document.pictureInPictureElement={};assert.equal(position(),-1);
 page.document.pictureInPictureElement=null;
 const select=player.querySelector;
 player.querySelector=()=>null;
 assert.equal(position(),-1);
 location.pathname='/feed/subscriptions';assert.equal(position(),0);
 location.pathname='/embed/Abc-123_456';assert.equal(position(),-1);
 player.querySelector=select;assert.equal(position(),47);
 video.currentTime=0;video.played={length:0};location.search='?start=47';
 assert.equal(position(),-1);assert.equal(position(false),-1);
 video.currentTime=18.71;assert.equal(position(),18);
 page.listeners.input({isTrusted:true});assert.equal(position(),-1);
 const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
 const b={dataset:{},classList:{toggle(k,v){this[k]=v;}},setAttribute(k,v){this[k]=v;}};
 const render=vm.runInNewContext(html.slice(html.indexOf('function renderYoutubeMode('),html.indexOf('function renderState(s)'))+';renderYoutubeMode',{$:id=>{assert.equal(id,'youtube-lite');return b;}});
 render('watch');assert.equal(b.textContent,'Lite');assert.equal(b.classList.hidden,false);
 render('player');assert.equal(b.textContent,'Full YouTube');assert.equal(b.classList.hidden,false);
 render('');assert.equal(b.classList.hidden,true);
 assert.equal(html.match(/id="youtube-lite"/g).length,1);
 assert(html.includes("$('youtube-lite').onclick=()=>send('youtube_lite')"));
 console.log('YouTube Lite toolbar, playback positions and guarded idle checks passed.');
}

// The Lite player must return once on a visible player error, never after
// navigation, successful playback, or inside someone else's embedded video.
{
 const script=fs.readFileSync(path.join(__dirname,'../ui/youtube-fallback.js'),'utf8');
 const expected='https://www.youtube.com/embed/Abc-123_456?playsinline=1&start=15';
 const watch='https://www.youtube.com/watch?v=Abc-123_456&t=15s';
 function setup(frame=false,initial=false) {
   const calls=[],listeners={};
   let change,timeout,visible=initial,closed=false;
   const location={href:expected,replace:s=>calls.push(s)};
   const events={addEventListener:(type,cb)=>listeners[type]=cb,removeEventListener:type=>delete listeners[type]};
   const window={...events};window.top=frame?{}:window;
   const document={...events,documentElement:{},querySelector:s=>s==='#movie_player'?null:{getClientRects:()=>visible?[{}]:[]}};
   const MutationObserver=class{constructor(cb){change=cb}observe(){} disconnect(){closed=true}};
   vm.runInNewContext('('+script+')(expected,watch)',{expected,watch,document,window,location,MutationObserver,
      getComputedStyle:()=>({visibility:'visible'}),setTimeout:cb=>{timeout=cb;return 1},clearTimeout:()=>{}});
   return {calls,listeners,location,show:()=>{visible=true;change?.()},expired:()=>timeout?.(),closed:()=>closed};
 }
 let p=setup();
 assert.deepEqual(p.calls,[]);p.show();p.show();assert.deepEqual(p.calls,[watch]);assert(p.closed());
 p=setup(false,true);assert.deepEqual(p.calls,[watch]);
 p=setup(true,true);assert.deepEqual(p.calls,[]);
 p=setup();p.listeners.playing({target:{matches:()=>true}});p.show();assert.deepEqual(p.calls,[]);assert(p.closed());
 p=setup();p.location.href='https://www.youtube.com/watch?v=something';p.show();assert.deepEqual(p.calls,[]);assert(p.closed());
 p=setup();p.expired();p.show();assert.deepEqual(p.calls,[]);assert(p.closed());
 p=setup();p.listeners.pagehide();p.show();assert.deepEqual(p.calls,[]);assert(p.closed());
 console.log('Lite recovery at 15s, delayed errors, iframe isolation and cleanup passed.');
}

{
 const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
 const source=(from,until)=>html.slice(html.indexOf(from),html.indexOf(until,html.indexOf(from)+1));
 const clean=vm.runInNewContext(source('function cleanShareLink(','function addCleanLink(')+';cleanShareLink',{URL});
 const sample='https://example.org/watch?v=a%2Fb&t=15s&tag=x+y&tag=y%20z';
 assert.equal(clean(sample+'&utm_medium=social&FBCLID=click&%75tm_source=x#time'),sample+'#time');
 assert.equal(clean('https://example.org/?utm_medium=social#hello'),'https://example.org/#hello');
 assert.equal(clean(sample+'&token=t&utm_source=x'),sample+'&token=t&utm_source=x');
 assert.equal(clean(sample+'#?gclid=123'),sample+'#?gclid=123');
 for(const raw of ['file:///a','velocity://settings','javascript:void(0)','https://u:p@example.org/'])assert.equal(clean(raw),null);
 const tabs=[{id:1,title:'one'},{id:2,title:'two'}],seen=[];
 let previous={classList:{remove:()=>seen.push('off')}},next={classList:{add:()=>seen.push('on')},scrollIntoView:()=>seen.push('scroll')};
 const list={querySelector:s=>s==='.tab.active'?previous:s==='[data-tab-id="2"]'?next:null};
 const ctx={lastActive:1,S:{settings:{ui_animations:false}},$:()=>list,clearGlassTabHover(){}};
 const changed=vm.runInNewContext(source('let stripSnapshot=[];','function trimParkedVideo(')+';tabStripChanged',ctx);
 assert.equal(changed(1,tabs),true);
 assert.equal(changed(1,tabs),false);
 assert.equal(changed(2,tabs),false);
 assert.deepEqual(seen,['off','on','scroll']);
 ctx.lastActive=2;tabs[0].title='New title';assert.equal(changed(2,tabs),true);
 tabs[0].group={id:'a',collapsed:true};assert.equal(changed(2,tabs),true);assert.equal(changed(1,tabs),true);
 for(const key of ['block_camera','block_microphone','block_notifications','block_location']){
   assert(html.includes("st.control,'"+key+"'"));
 }
 console.log('Clean link preservation, tab reuse and privacy settings passed.');
}
