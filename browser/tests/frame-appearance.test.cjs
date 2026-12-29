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
