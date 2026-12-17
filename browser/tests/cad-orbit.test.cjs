// Run with node tests/cad-orbit.test.cjs. Exercise the actual viewport basis.
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict');
const queue=[],draw={setTransform(){},createLinearGradient(){return {addColorStop(){}}},fillRect(){},createImageData(w,h){return {data:new Uint8ClampedArray(w*h*4)};}};
const canvas=()=>({clientWidth:800,clientHeight:600,getContext(){return draw}});
const ctx=vm.createContext({document:{createElement:canvas},devicePixelRatio:1,ResizeObserver:class{observe(){}},
 requestAnimationFrame:f=>{queue.push(f);return queue.length},setTimeout:()=>1,clearTimeout(){}});
vm.runInContext(fs.readFileSync(path.join(__dirname,'../ui/cad-view.js'),'utf8'),ctx);
const state={mesh:{min:[0,0,0],max:[0,0,0],tris:[]},project:{features:[]},grid:false,selected:-1,sketch:null,invertY:false};
let basis;
const view=ctx.velocityViewport(canvas(),{},state,b=>basis=b);
function paint(){while(queue.length)queue.shift()();}
function iso(){view.view('iso');paint();}
iso();const initial=basis.w[2];
view.orbit(0,20);paint();assert(basis.w[2]<initial,'down reduces pitch by default');
iso();view.orbit(0,-20);paint();assert(basis.w[2]>initial,'up increases pitch by default');
state.invertY=true;
iso();view.orbit(0,20);paint();assert(basis.w[2]>initial,'invert reverses vertical drag');
iso();view.orbit(0,-20);paint();assert(basis.w[2]<initial,'invert reverses upward drag');
iso();view.orbit(20,0);paint();const inverted=basis;
state.invertY=false;iso();view.orbit(20,0);paint();assert.deepEqual(basis.w,inverted.w,'horizontal direction unchanged');
view.view('top');paint();const normal=view.unproject(200,300);
state.invertY=true;view.view('top');paint();assert.deepEqual(view.unproject(200,300),normal,'sketch coordinates unchanged');
view.pan(0,20);paint();const panned=view.unproject(200,300);
state.invertY=false;view.view('top');paint();view.pan(0,20);paint();assert.deepEqual(view.unproject(200,300),panned,'panning unchanged');
console.log('Orbit: vertical directions, horizontal orbit, panning and sketch coordinates passed.');
