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
function adsHarness(host){
 const events={},winEvents={};let timerCount=0,tick=null,now=0,clicks=0,marker=false,skip=false,limit=16,styles=[];
 const video={muted:false,playbackRate:1,paused:false,seeking:false,readyState:4,currentTime:0};
 let playback=1;
 Object.defineProperty(video,'playbackRate',{get:()=>playback,set:v=>{if(v>limit)throw Error('unsupported playback rate');playback=v;}});
 const adLabel={hidden:false,getAttribute:()=>null,getClientRects:()=>[1]};
 const skipButton={disabled:false,getClientRects:()=>[1],click(){clicks++;}};
 const classes=new Set(['ad-showing']);
 const player={querySelector:s=>s==='video'?video:s.includes('ytp-skip')&&skip?skipButton:s.includes('video-ad-label')&&marker?adLabel:null,classList:{contains:s=>classes.has(s)}};
 const document={documentElement:null,head:null,addEventListener(n,f){events[n]=f;},createElement(){return {isConnected:false,remove(){this.isConnected=false;}};},querySelector(s){return s==='#movie_player'||s==='[data-a-target="video-player"]'?player:s.includes('video-ad-label')&&marker?adLabel:null;}};
 const window={addEventListener(n,f){winEvents[n]=f;}};window.top=window;
 vm.runInNewContext(adsScript,{window,document,location:{hostname:host},Date:{now:()=>now},setInterval(f){timerCount++;tick=f;return 1;},clearInterval(){timerCount--;tick=null;}});
 return {window,document,events,winEvents,video,classes,player,adLabel,styles,mark(v){marker=v;},limit(v){limit=v;},root(){document.documentElement={append(s){s.isConnected=true;styles.push(s);}};},timers(){return timerCount;},advance(ms){now+=ms;tick?.();},enableSkip(){skip=true;},clicks:()=>clicks};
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
a=adsHarness('www.twitch.tv');a.root();a.window.__velocityAds(false,true,true);assert.equal(a.video.playbackRate,1);
a.mark(true);a.advance(150);assert.equal(a.video.playbackRate,15);
a.adLabel.hidden=true;a.advance(150);assert.equal(a.video.playbackRate,1);assert.equal(a.video.muted,false);
a.adLabel.hidden=false;a.mark(false);a.advance(150);assert.equal(a.video.playbackRate,1);
assert(a.styles[0].textContent.includes('display-ad'));assert(!a.styles[0].textContent.includes('video-ad-label'));
a.window.__velocityAds(false,false,true);assert.equal(a.timers(),0);assert(a.styles[0].isConnected);
a.window.__velocityAds(false,false,false);assert(!a.styles[0].isConnected);
a=adsHarness('www.twitch.tv');a.root();a.limit(8);a.mark(true);a.window.__velocityAds(false,true,false);assert.equal(a.video.playbackRate,8);
a.mark(false);a.advance(150);assert.equal(a.video.playbackRate,1);
console.log('15x video ad detection, skip, stall recovery, independent blocking and ordinary playback restoration passed.');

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
 const ctx=vm.createContext({S,innerWidth:1200,svg:n=>n,hideBox(){},closeDownloads(){},reportOverlay(){},active:()=>({url:"https://chromewebstore.google.com/detail/test/abcdefghijklmnopabcdefghijklmnop"}),page:(a,b)=>[new Item("section","",a)],closeEasy(){},closeMainMenu(){},$:id=>({'extension-menu':menu,'extension':puzzle,'pinned-extensions':pinned}[id]),el:(...a)=>new Item(...a),btn:(label,action,cls)=>Object.assign(new Item('button',cls,label),{action}),send:(cmd,data)=>calls.push({cmd,...data})});
 vm.runInContext(code,ctx);
 assert(!/\.toolbar[^{}]*#extension[^{}]*\{display:none!important\}/.test(html));
 assert(html.includes("$('extension').onclick=toggleExtensionMenu;"));
 assert(html.includes("menuItem('Extensions',openExtensionManager)"));
 ctx.openExtensionManager();assert.equal(calls.pop().cmd,'extension_manager');
 const rows=new Item('div');ctx.extensionRows(rows);
 rows.children[0].children.find(n=>n.label==='Open').action();
 assert.deepEqual(JSON.parse(JSON.stringify(calls.pop())),{cmd:'extension_open',id:'test',options:false,anchor:50});
 rows.children.find(n=>n.label==='Options').action();
 assert.deepEqual(JSON.parse(JSON.stringify(calls.pop())),{cmd:'extension_open',id:'test',options:true});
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
 // The automatic Store route presents permission review first, never
 // auto-installs, and requires a separate user action.
 S.extension_status='Developer signature checked. Review permissions before installing.';
 S.extension_pending={name:'Test',version:'1',path:'managed/test',permissions:['tabs','https://example.com/*']};
 const pane=ctx.extensionsPage();
 assert.equal(pane.children[1].children[0].label,'Review Test · v1');
 assert(pane.children[1].children.some(n=>n.label==='tabs'));
 assert(!calls.length);
 pane.children[1].children.find(n=>n.label==='Add extension').action();
 assert.equal(calls.pop().cmd,'extension_install');
 pane.children[1].children.find(n=>n.label==='Cancel').action();
 assert.equal(calls.pop().cmd,'extension_cancel');
 console.log('Extension compact menu, anchored action popup, icon, pin, dismissal, Options and Store permission controls passed.');
}
