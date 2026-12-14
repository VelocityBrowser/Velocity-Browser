const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm');
const src=fs.readFileSync(require('node:path').join(__dirname,'../ui/performance.js'),'utf8').split('// Conservative sleep guard:')[1];
const script=src.slice(src.indexOf('\n(()=>'));
function setup(){let listeners={},videos=[],iframe=null;const ctx=vm.createContext({window:{},navigator:{mediaDevices:{getUserMedia(){return 'original';}}},document:{addEventListener(n,f){listeners[n]=f;},querySelector(){return iframe;},querySelectorAll(){return videos;}}});vm.runInContext(script,ctx);return {ctx,listeners,videos,setIframe(x){iframe=x},can(){return ctx.window.__velocityCanSleep();}};}
let a=setup();assert.equal(a.can(),true);a.videos.push({paused:false,ended:false});assert.equal(a.can(),false);a.videos[0].paused=true;assert.equal(a.can(),true);a.videos[0].srcObject={};assert.equal(a.can(),false);
a=setup();a.listeners.input({isTrusted:true,target:{matches:()=>true}});assert.equal(a.can(),false);
a=setup();assert.equal(a.ctx.navigator.mediaDevices.getUserMedia(),'original');assert.equal(a.can(),false);
a=setup();a.setIframe({});assert.equal(a.can(),false);console.log('8 sleep guard checks passed.');
