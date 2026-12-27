// Optional local regression test: node tests/start-page-artwork.test.cjs
const assert=require('node:assert/strict');
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
const helpers=html.slice(html.indexOf('function localArtwork('),html.indexOf('function siteMark('));
const ctx=vm.createContext({URL});
vm.runInContext(helpers,ctx);
const test=(expression,expected)=>assert.equal(vm.runInContext(expression,ctx),expected);
test("localArtwork('12345678-1234-1234-1234-123456789abc')",'/artwork/12345678-1234-1234-1234-123456789abc.png');
test("localArtwork('../../state.json')",'');
test("faviconSource('https://example.com/icon.png')",'');
test("faviconSource('data:image/svg+xml;base64,AAAA')",'');
test("faviconSource('data:image/png;base64,AAAA')",'data:image/png;base64,AAAA');
test("websiteOrigin('https://example.com/page')",'https://example.com');
assert(!html.includes('RUST CORE  •  NO INTERFACE ANIMATIONS  •  LOCAL START PAGE'));
assert(html.includes('Customise start page'));
console.log('Start-page artwork checks passed.');

test("localArtwork('12345678-1234-1234-1234-123456789abc.gif')",'/artwork/12345678-1234-1234-1234-123456789abc.gif');
test("localArtwork('../../state.gif')",'');
{
const code=html.slice(html.indexOf('let homeSuggestionId='),html.indexOf('function home(){'));
new Function("class Node{constructor(tag,cls='',text=''){this.tag=tag;this.children=[];this.value='';this.textContent=text;this.isConnected=true;this.attrs={};let c=new Set(cls.split(' '));this.classList={add:k=>c.add(k),remove:k=>c.delete(k),toggle:(k,v)=>v?c.add(k):c.delete(k),contains:k=>c.has(k)};}append(...n){this.children.push(...n)}replaceChildren(){this.children=[]}setAttribute(k,v){this.attrs[k]=v}removeAttribute(k){delete this.attrs[k]}blur(){document.activeElement=null;this.onblur?.()}}\nconst el=(...x)=>new Node(...x),svg=()=>'',document={activeElement:null},S={settings:{online_suggestions:true,search:'google'}},suggestCache=new Map(),sent=[],send=(cmd,p)=>sent.push({cmd,...p}),matches=q=>[{kind:'url',label:'History match',value:'https://example.com/',source:'History'}],direct=()=>false,searchUrl=q=>'https://www.google.com/search?q='+q;let task=null;const setTimeout=f=>(task=f,1),clearTimeout=()=>{task=null};"+code+"const check=(v,m)=>{if(!v)throw Error(m)};const input=el('input'),form=el('form');const wrap=homeSearch(form,input),box=wrap.children[1];document.activeElement=input;input.value='hello';input.oninput();check(box.children.length===3,'local suggestions');task();const req=sent.at(-1);check(req.cmd==='suggest','online request');homeSuggestionSession.receive({id:req.id,query:'hello',items:['hello world']});check(box.children.length===4,'remote suggestion');const ev={preventDefault(){},stopPropagation(){}};input.onkeydown({...ev,key:'ArrowUp'});form.onsubmit(ev);check(sent.at(-1).text.endsWith('hello world'),'keyboard selection');document.activeElement=input;input.value='new';input.oninput();homeSuggestionSession.receive({id:req.id,query:'hello',items:['stale']});check(box.children.length===3,'stale rejected');S.settings.online_suggestions=false;input.value='private';input.oninput();check(task===null,'offline preference');input.onkeydown({...ev,key:'Escape'});check(box.classList.contains('hidden'),'escape closes');")();
console.log('Home suggestions checks passed.');
}

// Verify custom images do not inherit Glow, Grid or Carbon styling, and zero
// actually removes the overlay instead of relying on a transparent gradient.
{
  const id='12345678-1234-1234-1234-123456789abc',image='url("/artwork/'+id+'.png")';
  const apply=vm.runInContext('applyStartWallpaper',ctx);
  function render(dim,fit='cover',art=id,wallpaper='glow'){
    const classes=[],scene={style:{},classList:{add:cls=>classes.push(cls)}};
    apply(scene,art,{wallpaper_dim:dim,wallpaper_fit:fit,wallpaper});
    return {classes,style:scene.style};
  }
  const none=render(0);
  assert.deepEqual(none.classes,['custom-wallpaper']);
  assert.equal(none.style.backgroundImage,image);
  assert.equal(none.style.backgroundSize,'cover');
  assert.equal(none.style.backgroundBlendMode,'normal');
  for(const dim of [10,20,35,50,70,90]){
    const current=render(dim);
    const alpha=dim/100;
    assert.equal(current.style.backgroundImage,'linear-gradient(rgba(0,0,0,'+alpha+'),rgba(0,0,0,'+alpha+')),'+image);
    assert.equal(current.style.backgroundSize,'100% 100%, cover');
    assert.deepEqual(current.classes,['custom-wallpaper']);
  }
  assert.equal(render(0,'contain').style.backgroundSize,'contain');
  assert.equal(render(50,'stretch').style.backgroundSize,'100% 100%, 100% 100%');
  assert.equal(render(undefined).style.backgroundImage,render(35).style.backgroundImage);
  assert.deepEqual(render(0,'cover','').classes,['wall-glow']);
  for(const builtIn of ['none','grid','glow','carbon'])
    assert.deepEqual(render(0,'cover',id,builtIn).classes,['custom-wallpaper']);
  console.log('Wallpaper: original image at None, progressive dimming, image fit, and built-in blending checks passed.');
}

(() => {
// Regression: opening an empty tab must not rebuild the live start-page surface.
const assert=require('node:assert/strict');
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
const home=html.slice(html.indexOf('function homeSignature(){'),html.indexOf('function renderState(s){'));
const dial=html.slice(html.indexOf('function dialSource('),html.indexOf('function renderTabs('));
const ctx=vm.createContext({URL,localArtwork:()=>'',faviconSource:v=>v||'',websiteOrigin:v=>{try{return new URL(v).origin}catch{return ''}},presetFavicon:()=>'',dialEditorOpen:false});
ctx.S={bookmarks:[],settings:{easy:{},mods:{active:'test',live:true},control:{}},speed_dials:[{url:'https://example.com/'}],dial_favicons:{},tabs:[{url:'velocity://newtab'}],notice:''};
ctx.speedDials=()=>ctx.S.speed_dials;
vm.runInContext(dial+'\n'+home,ctx);
const signature=()=>vm.runInContext('homeSignature()',ctx);
const original=signature();
ctx.S.tabs.push({url:'velocity://newtab'});
assert.equal(signature(),original,'new home tab should keep the same surface and wallpaper');
ctx.S.tabs.push({url:'https://unrelated.example/',favicon:'unrelated'});
assert.equal(signature(),original,'unrelated website favicon should not rebuild the start page');
ctx.S.tabs.push({url:'https://example.com/page',favicon:'example-icon'});
assert.notEqual(signature(),original,'a speed-dial favicon change must still redraw');
const newSignature=signature();
ctx.S.settings.easy.wallpaper_dim=50;
assert.notEqual(signature(),newSignature,'wallpaper preferences must still redraw');
const main=fs.readFileSync(path.join(__dirname,'../src/main.rs'),'utf8');
assert(main.includes('.with_maximized(true).with_visible(false)'));
assert(main.includes('Command::Presented=>'));
assert(html.includes("send('presented')"));
assert(main.includes('Event::SaveSession=>'));
console.log('Startup presentation and home-tab reuse regression checks passed.');

})();

// Frame appearance preferences are part of the shell regression suite.
require('./frame-appearance.test.cjs');
