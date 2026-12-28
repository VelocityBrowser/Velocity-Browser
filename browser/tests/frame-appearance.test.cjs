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
const context=vm.createContext({document:{documentElement:root},S:state,matchMedia:()=>({matches:false}),el:(...args)=>new Node(...args),btn:(_,action,cls)=>Object.assign(new Node('button',cls),{click:action}),send:(cmd,params)=>sent.push({cmd,...params})});
vm.runInContext(js,context);
const apply=vm.runInContext('applyAppearance',context),choices=vm.runInContext('frameChoices',context),save=vm.runInContext('saveFrameAppearance',context);
apply();assert.equal(root.dataset.frameStyle,'classic');assert.equal(root.dataset.uiMotion,'on');
const st={frame_theme:'classic',ui_animations:true,accent:'blue',reduce_motion:true};
const grid=choices(st,()=>save(st));assert.equal(grid.children.length,6);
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
assert.equal(root.dataset.frameStyle,'classic');assert.equal(root.dataset.uiMotion,'off');assert.equal(root.light,true);
assert(html.includes('@media(prefers-reduced-motion:no-preference)'));
assert(html.includes(':root[data-ui-motion="on"] .tab.active.tab-arrival::before'));
assert(html.includes('animation:none!important;transition:none!important'));
assert(html.includes('data-frame-control='));
console.log('Browser frame theme previews, immediate application, preference fallback, motion toggle and OS reduced-motion CSS checks passed.');

// All local pages use the same static material tokens as the selected frame.
const material=html.slice(html.indexOf('/* Shared material palette'),html.indexOf('</style>'));
for(const theme of ['frost','midnight','aurora','satin','clean']){
 const declaration=material.match(new RegExp(':root\\[data-frame-style="'+theme+'"\\]\\{([^}]+)\\}'))?.[1];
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
