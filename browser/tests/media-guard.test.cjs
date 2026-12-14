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
