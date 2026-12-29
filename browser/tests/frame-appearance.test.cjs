// Run with node tests/frame-appearance.test.cjs. Native persistence is covered by
// the Rust frame_appearance_round_trip test; actual Windows paint needs a desktop test.
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
const js=html.slice(html.indexOf('const frameThemes='),html.indexOf("matchMedia('(prefers-color-scheme: light)').addEventListener"));
class Node{
 constructor(tag,cls='',text=''){this.tagName=tag.toUpperCase();this.className=cls;this.textContent=text;this.children=[];this.dataset={};this.attrs={};this.classList={toggle:(name,value)=>{this[name]=value},remove:()=>{}};}
 append(...nodes){this.children.push(...nodes)}
 setAttribute(k,v){this.attrs[k]=v}
 querySelectorAll(q){return this.children.filter(n=>'.'+n.className===q)}
}
const root=new Node('html'),sent=[],state={settings:{easy:{appearance:'dark'},accent:'blue',reduce_motion:true}};
const context=vm.createContext({clearGlassTabHover:()=>{},document:{documentElement:root},S:state,matchMedia:()=>({matches:false}),el:(...args)=>new Node(...args),btn:(_,action,cls)=>Object.assign(new Node('button',cls),{click:action}),send:(cmd,params)=>sent.push({cmd,...params})});
vm.runInContext(js,context);
const apply=vm.runInContext('applyAppearance',context),choices=vm.runInContext('frameChoices',context),save=vm.runInContext('saveFrameAppearance',context);
apply();assert.equal(root.dataset.frameStyle,'frost');assert.equal(root.dataset.uiMotion,'on');
const st={frame_theme:'classic',ui_animations:true,accent:'blue',reduce_motion:true};
const grid=choices(st,()=>save(st));assert.equal(grid.children.length,14);
for(const button of grid.children){
 button.click();
 assert.equal(button.attrs['aria-pressed'],'true');
 assert.equal(grid.children.filter(b=>b.attrs['aria-pressed']==='true').length,1);
 const theme=button.children[0].dataset.frameStyle;
 assert.equal(root.dataset.frameStyle,theme);
 assert.deepEqual(sent.at(-1),{cmd:'frame_appearance',theme,animations:true,colour:null,radius:null});
 assert(html.includes('[data-frame-style="'+theme+'"]'),theme+' dark palette missing');
 assert(html.includes(':root.light[data-frame-style="'+theme+'"]'),theme+' light palette missing');
}
st.frame_colour='#dd4578';st.frame_radius=12;save(st);assert.equal(root.dataset.frameCustom,'yes');assert.equal(root.dataset.frameCorners,'yes');assert.equal(sent.at(-1).colour,'#dd4578');assert.equal(sent.at(-1).radius,12);
st.ui_animations=false;save(st);assert.equal(root.dataset.uiMotion,'off');assert.equal(sent.at(-1).animations,false);
assert.equal(st.accent,'blue');assert.equal(st.reduce_motion,true);
state.settings.frame_theme='invalid';state.settings.ui_animations=false;state.settings.easy.appearance='light';apply();
assert.equal(root.dataset.frameStyle,'frost');assert.equal(root.dataset.uiMotion,'off');assert.equal(root.light,true);
assert(html.includes('@media(prefers-reduced-motion:no-preference)'));
assert(html.includes(':root[data-ui-motion="on"] .tab.active.tab-arrival::before'));
assert(html.includes('animation:none!important;transition:none!important'));
assert(html.includes('data-frame-control='));
console.log('Browser frame theme previews, immediate application, preference fallback, motion toggle and OS reduced-motion CSS checks passed.');

// All local pages use the same static material tokens as the selected frame.
const material=html.slice(html.indexOf('/* Shared material palette'),html.indexOf('</style>'));
for(const theme of ['frost','midnight','aurora','satin','clean','obsidian','nebula','inferno','deep-ocean','emerald','titanium','amethyst','solar']){
 const declaration=material.match(new RegExp('(?:\\:root)?\\[data-frame-style="'+theme+'"\\]\\{([^}]+)\\}'))?.[1];
 assert(declaration,theme+' material missing');
 for(const mode of ['light','dark'])for(const token of ['bg','panel','raised','line','text','muted'])
  assert(declaration.includes('--material-'+mode+'-'+token+':'),theme+' '+mode+' '+token+' missing');
}
for(const selector of ['.surface','.settings-nav','.mod-card','.mods-detail','.mini-pop','.extension-flyout','.home-suggestions','.metric','.welcome-card'])
 assert(material.includes(selector),selector+' material missing');
assert(material.includes(':not([data-frame-style="classic"])'));
assert(material.includes(':not(.mod-wallpaper):not(.custom-wallpaper)'));
assert(!/backdrop-filter|animation:|transition:/.test(material));
const cad=fs.readFileSync(path.join(__dirname,'../ui/cad.js'),'utf8');
assert(cad.includes('var(--material-light-panel,#fff)'));
assert(cad.includes('var(--material-dark-panel,#232a36)'));
console.log('Shared local page palettes, wallpaper isolation and CAD material inheritance passed.');

// Hover uses one deferred paint per burst, stops without any idle work, respects
// user preferences, and never moves or blocks tab hit targets.
{
 const rust=fs.readFileSync(path.join(__dirname,'../src/main.rs'),'utf8');
 assert(rust.includes('frame_theme:"frost".into()'));
 const ids=grid.children.map(b=>b.children[0].dataset.frameStyle);
 const whitelist=rust.match(/fn valid_frame_theme[^\n]+/)[0];
 assert.equal(new Set(ids).size,14);
 for(const id of ids)assert(whitelist.includes('"'+id+'"'),id+' Rust allowlist');
 assert.equal(grid.children[0].children[1].textContent,'Liquid Glass');
 assert(html.includes('id="new" type="button"'));
 assert(html.includes('M8 3v10M3 8h10'));
 assert(html.includes('display:grid;place-items:center;padding:0;flex:0 0 32px'));
 const handlers={},win={},mediaListeners={};let next=0,queued=new Map(),reads=0;
 const pref={matches:true,addEventListener:(n,f)=>mediaListeners[n]=f};
 const makeTab=()=>{const classes=new Set(),style=new Map();const t={
  classes,style:{setProperty:(k,v)=>style.set(k,v)},values:style,
  classList:{add:x=>classes.add(x),remove:x=>classes.delete(x)},
  closest:()=>t,getBoundingClientRect:()=>{reads++;return {left:10,top:20,width:120,height:40}}};return t;};
 const a=makeTab(),b=makeTab(),list={contains:t=>t===a||t===b,addEventListener:(n,f)=>handlers[n]=f};
 const r={dataset:{frameStyle:'frost',uiMotion:'on'}};
 const script=html.slice(html.indexOf('function installGlassTabHover('),html.indexOf('const clearGlassTabHover='));
 const context=vm.createContext({window:{addEventListener:(n,f)=>win[n]=f},matchMedia:()=>pref,
  requestAnimationFrame:f=>{queued.set(++next,f);return next},cancelAnimationFrame:id=>queued.delete(id)});
 vm.runInContext(script,context);
 const clear=vm.runInContext('installGlassTabHover',context)(list,r);
 const move=(tab,x=30,y=40,extra={})=>handlers.pointermove({target:tab,pointerType:'mouse',buttons:0,clientX:x,clientY:y,...extra});
 const flush=()=>{const frames=[...queued.values()];queued.clear();for(const fn of frames)fn();};
 move(a);move(a,42,50);assert.equal(queued.size,1);assert.equal(reads,0);flush();
 assert.equal(reads,1);assert(a.classes.has('glass-hover'));assert.equal(a.values.get('--bubble-x'),'32px');assert.equal(a.values.get('--bubble-y'),'30px');assert.equal(queued.size,0);
 move(b);flush();assert(!a.classes.has('glass-hover'));assert(b.classes.has('glass-hover'));
 handlers.pointerleave();assert(!b.classes.has('glass-hover'));assert.equal(queued.size,0);
 move(a);handlers.dragstart();assert.equal(queued.size,0);
 move(a,30,40,{pointerType:'touch'});assert.equal(queued.size,0);
 move(a,30,40,{buttons:1});assert.equal(queued.size,0);
 move(a);flush();pref.matches=false;mediaListeners.change();assert(!a.classes.has('glass-hover'));move(a);assert.equal(queued.size,0);
 pref.matches=true;r.dataset.uiMotion='off';move(a);assert.equal(queued.size,0);
 r.dataset.uiMotion='on';r.dataset.frameStyle='solar';move(a);assert.equal(queued.size,0);
 r.dataset.frameStyle='frost';move(a);win.blur();assert.equal(queued.size,0);
 move(a);flush();clear();assert(!a.classes.has('glass-hover'));
 // A first-run or upgraded profile must pause only its verified bundled extension.
 const gate=rust.slice(rust.indexOf('fn default_web_themes_off'),rust.indexOf('fn extension_run'));
 assert(gate.includes('bundled_web_themes_opt_in_ready'));
 assert(gate.includes('bundled_extensions::is_bundled(&self.dir,m)'));
 assert(gate.includes('extensions::Operation::Enable(id,false)'));
 assert(gate.includes('if !row.enabled'));
 assert(rust.includes('self.default_web_themes_off(){return;}'));
 console.log('14 native themes, centered new-tab glyph, bounded glass hover and opt-in bundled themes wiring passed.');
}

// Exercise the real address bar and start-page command paths offline.
{
 const out=[],elements=new Map(),doc={activeElement:null};
 class Field extends Node {
  constructor(...args){
   super(...args);this.value='';this.isConnected=true;this.style={};
   this.classList={add:()=>{},remove:()=>{},toggle:()=>{}};
  }
  addEventListener(key,fn){this[key]=fn}
  replaceChildren(...children){this.children=children}
  removeAttribute(k){delete this.attrs[k]}
  getBoundingClientRect(){return {left:0,width:460}}
  blur(){doc.activeElement=null;this.onblur?.()}
  select(){}
 }
 const get=id=>{if(!elements.has(id))elements.set(id,new Field('div'));return elements.get(id)};
 const state={active:1,tabs:[
  {id:1,url:'https://current.example/'},{id:2,url:'https://repo.example/foo',title:'Velocity',group:{name:'Browser'},sleeping:true},
  {id:3,url:'https://music.example/',title:'My music',audio:true},{id:4,url:'velocity://settings'}],
  settings:{online_suggestions:true,search:'google'},usage:{available:false},ads:2,trackers:3};
 const ctx=vm.createContext({URL,S:state,HOME:'velocity://newtab',window:{addEventListener(){}},document:doc,
  $:get,el:(...args)=>new Field(...args),svg:()=>'',reportOverlay(){},closeEasy(){},active:()=>state.tabs[0],
  clearTimeout(){},setTimeout(){throw Error('tab queries must never request remote suggestions')},
  send:(cmd,p)=>out.push({cmd,...p})});
 const part=(start,end)=>html.slice(html.indexOf(start),html.indexOf(end,html.indexOf(start)));
 vm.runInContext(part("const box=$('omnibox')",'/*__VELOCITY_CAD__*/')+
  part('function websiteOrigin(','function siteMark(')+part('let homeSuggestionId=','function velocityHero(')+
  part('function updatePulse(','function home(){'),ctx);
 const e={preventDefault(){},stopPropagation(){}},address=get('address'),form=get('addressform');
 function query(text){doc.activeElement=address;address.onfocus();address.value=text;address.input({});}
 query('@tabs');assert.equal(get('omnibox').children.length,3);
 address.keydown({...e,key:'ArrowDown'});form.onsubmit(e);assert.deepEqual(out.at(-1),{cmd:'select',id:3});
 query('@tabs something secret');address.keydown({...e,key:'ArrowUp'});form.onsubmit(e);
 assert(!out.some(x=>x.cmd==='navigate'||x.cmd==='suggest'));
 const search=new Field('input'),homeForm=new Field('form'),wrap=ctx.homeSearch(homeForm,search);
 doc.activeElement=search;search.value='@TABS browser velo';search.oninput();
 assert.equal(wrap.children[1].children.length,2);homeForm.onsubmit(e);
 assert.deepEqual(out.at(-1),{cmd:'select',id:2});
 doc.activeElement=search;search.value='@tabs music';search.oninput();state.tabs.splice(2,1);
 homeForm.onsubmit(e);assert.deepEqual(out.at(-1),{cmd:'select',id:2});
 doc.activeElement=search;search.value='@tabs unmatched';search.oninput();homeForm.onsubmit(e);
 assert(!out.some(x=>x.cmd==='navigate'||x.cmd==='suggest'));
 assert.equal(ctx.tabQuery('@tabstop'),false);
 ctx.updatePulse();assert.equal(get('pulse-ram').textContent,'Sampling RAM…');
 state.usage={available:true,memory_mb:367};ctx.updatePulse();
 assert.equal(get('pulse-ram').textContent,'367 MB RAM');assert.equal(get('pulse-asleep').textContent,'1 sleeping');
 assert.equal(get('pulse-blocked').textContent,'5 blocked');
 console.log('Local tab selection, no-match privacy, stale targets and performance widget passed.');
}

// One origin scan per snapshot, including sidebar + home + editor consumers.
{
 let reads=0;
 const tabs=Array.from({length:100},(_,i)=>({url:'https://site'+i+'.example/path',favicon:'icon'+i}));
 const ctx=vm.createContext({S:{tabs},websiteOrigin:v=>{reads++;return new URL(v).origin},
  localArtwork:()=>'',faviconSource:v=>v||'',presetFavicon:()=>''});
 vm.runInContext(html.slice(html.indexOf('function dialSource('),html.indexOf('function renderTabs(')),ctx);
 for(let i=0;i<20;i++)assert.equal(ctx.dialSource({url:tabs[99-i].url}),'icon'+(99-i));
 assert.equal(reads,120);
 ctx.S.tabs=tabs.map(t=>({...t,favicon:'updated'}));assert.equal(ctx.dialSource({url:tabs[0].url}),'updated');
 assert.equal(html.split('__VELOCITY_SITE_ICONS_JSON__').length-1,1);
 console.log('Icon index performance budget and native state invalidation passed.');
}

// Preserve the approved start design and a single solid active-tab indicator.
assert(!html.includes('class="velocity-type"'));
assert(!html.includes('.slipstream'));
assert(html.includes('<h1><em>V</em>elocity.</h1><p>Less noise. More speed.</p>'));
const frostLine=html.match(/:root\[data-frame-style="frost"\] \.tabsbar \.tab\.active:before\{([^}]+)\}/)?.[1];
assert(frostLine?.includes('clip-path:none'));
assert(frostLine?.includes('height:2px'));
assert(!html.includes('.tabsbar .tab.active:not(.grouped):before'));
assert(html.includes("brave:'https://search.brave.com/search'"));
console.log('Original start page, continuous Liquid Glass tab indicator and Brave Search option passed.');
