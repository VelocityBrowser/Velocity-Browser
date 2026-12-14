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
