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
 const events={},winEvents={};let timerCount=0,tick=null,now=0,clicks=0;
 const video={muted:false,playbackRate:1,paused:false,seeking:false,readyState:4,currentTime:0};
 const classes=new Set(['ad-showing']);
 const player={querySelector:s=>s==='video'?video:null,classList:{contains:s=>classes.has(s)}};
 const document={documentElement:null,head:null,addEventListener(n,f){events[n]=f;},createElement(){return {isConnected:false,remove(){this.isConnected=false;}};},querySelector(s){return s==='#movie_player'||s==='[data-a-target="video-player"]'?player:null;}};
 const window={addEventListener(n,f){winEvents[n]=f;}};window.top=window;
 vm.runInNewContext(adsScript,{window,document,location:{hostname:host},Date:{now:()=>now},setInterval(f){timerCount++;tick=f;return 1;},clearInterval(){timerCount--;tick=null;}});
 return {window,document,events,winEvents,video,classes,player,root(){document.documentElement={append(s){s.isConnected=true;}};},timers(){return timerCount;},advance(ms){now+=ms;tick?.();},enableSkip(){const button={disabled:false,getClientRects:()=>[1],click(){clicks++;}};player.querySelector=s=>s==='video'?video:button;},clicks:()=>clicks};
}
let a=adsHarness('www.youtube.com');
a.window.__velocityAds(true,false);assert.equal(a.timers(),0);
a.root();a.events.DOMContentLoaded();assert.equal(a.timers(),1);assert.equal(a.video.playbackRate,4);
a.window.__velocityAds(true,false);assert.equal(a.timers(),1);
a.advance(1400);assert.equal(a.video.playbackRate,2);
a.advance(1400);assert.equal(a.video.playbackRate,1);
a.advance(200);assert.equal(a.video.playbackRate,1);
a.classes.clear();a.advance(200);assert.equal(a.video.muted,false);
a.classes.add('ad-showing');a.events['yt-navigate-finish']();assert.equal(a.video.playbackRate,4);
a.enableSkip();a.advance(220);a.advance(220);assert.equal(a.clicks(),1);
a.window.__velocityAds(false,false);assert.equal(a.timers(),0);assert.equal(a.video.playbackRate,1);
a=adsHarness('www.twitch.tv');a.root();a.window.__velocityAds(false,true);assert.equal(a.video.playbackRate,1);
console.log('Video ad lifecycle and stall-recovery checks passed.');

{
const pip=fs.readFileSync(path.join(__dirname,'../ui/picture-in-picture.js'),'utf8');
new Function("class Video{constructor(){this.isConnected=true;this.readyState=4;this.videoWidth=640;this.disablePictureInPicture=false;this.calls=0;}getBoundingClientRect(){return {width:640,height:360,left:10,top:10,right:650,bottom:370}}requestPictureInPicture(){this.calls++;document.pictureInPictureElement=this;return Promise.resolve({});}}\nconst video=new Video(),events={},winEvents={};let pending=null,createdButton=null;const document={pictureInPictureEnabled:true,fullscreenElement:null,hidden:false,pictureInPictureElement:null,querySelectorAll:()=>[video],addEventListener:(k,f)=>events[k]=f,documentElement:{append(n){n.isConnected=true}},createElement(tag){const n={style:{},isConnected:false,events:{},attachShadow(){return {append(){}}},matches:()=>false,setAttribute(){},addEventListener(k,f){this.events[k]=f;}};if(tag==='button')createdButton=n;return n;},exitPictureInPicture(){this.pictureInPictureElement=null;return Promise.resolve();}};const window={addEventListener:(k,f)=>winEvents[k]=f};window.top=window;const HTMLVideoElement=Video,innerWidth=1000,innerHeight=700,requestAnimationFrame=f=>(pending=f,1);"+pip+"events.pointermove({clientX:320,clientY:180});pending();if(!createdButton)throw Error('no pop out button');createdButton.events.click({isTrusted:false,stopPropagation(){}});if(video.calls)throw Error('untrusted click');createdButton.events.click({isTrusted:true,stopPropagation(){}});if(video.calls!==1||document.pictureInPictureElement!==video)throw Error('native pop out not requested');createdButton.events.click({isTrusted:true,stopPropagation(){}});if(document.pictureInPictureElement)throw Error('did not return video');")();
console.log('Video pop-out click checks passed.');
}
