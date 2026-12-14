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


// Ad controller must survive document-start before <html> exists, and restart
// after a same-document navigation without a manual off/on toggle.
const adsScript=fs.readFileSync(path.join(__dirname,'../ui/adblock.js'),'utf8');
function adsHarness(host){
 const events={},winEvents={};let observerCount=0,timerCount=0;
 const video={muted:false,playbackRate:1};
 const classes=new Set(['ad-showing']);
 const player={querySelector:s=>s==='video'?video:null,classList:{contains:s=>classes.has(s)}};
 const document={documentElement:null,head:null,addEventListener(n,f){events[n]=f;},createElement(){return {isConnected:false,remove(){this.isConnected=false;}};},querySelector(s){return s==='#movie_player'||s==='[data-a-target="video-player"]'?player:null;}};
 const window={addEventListener(n,f){winEvents[n]=f;}};window.top=window;
 class MutationObserver{constructor(){}observe(){observerCount++;}disconnect(){observerCount--;}}
 vm.runInNewContext(adsScript,{window,document,location:{hostname:host},MutationObserver,setInterval(){timerCount++;return 1;},clearInterval(){timerCount--;},setTimeout(){}});
 return {window,document,events,winEvents,video,classes,root(){document.documentElement={append(s){s.isConnected=true;}};},counts(){return [observerCount,timerCount];}};
}
let a=adsHarness('www.youtube.com');
a.window.__velocityAds(true,false);assert.deepEqual(a.counts(),[0,0]);
a.root();a.events.DOMContentLoaded();assert.deepEqual(a.counts(),[1,1]);assert.equal(a.video.playbackRate,16);
a.winEvents.pageshow();assert.deepEqual(a.counts(),[1,1]);
a.classes.clear();a.events['yt-navigate-finish']();assert.equal(a.video.playbackRate,1);assert.equal(a.video.muted,false);
a.window.__velocityAds(false,false);assert.deepEqual(a.counts(),[0,0]);
a=adsHarness('www.twitch.tv');a.root();a.window.__velocityAds(false,true);assert.equal(a.video.playbackRate,1);
console.log('Video ad lifecycle checks passed.');
