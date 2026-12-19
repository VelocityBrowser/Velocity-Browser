const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
const rust=fs.readFileSync(path.join(__dirname,'../src/main.rs'),'utf8');
class Node {
 constructor(tag,cls='',text=''){this.tag=tag;this.children=[];this.textContent=text;this.attrs={};this.dataset={};this.value='';this.hidden=false;const c=new Set(cls.split(' '));this.classList={add:k=>c.add(k),contains:k=>c.has(k),toggle:(k,v)=>v?c.add(k):c.delete(k)};this.style={setProperty:(k,v)=>this.style[k]=v,removeProperty:k=>delete this.style[k]};}
 append(...nodes){this.children.push(...nodes);}
 replaceChildren(){this.children=[];}
 setAttribute(k,v){this.attrs[k]=v;}
 setCustomValidity(v){this.error=v;}
 reportValidity(){this.reported=true;}
 getBoundingClientRect(){return {left:0,top:0,width:100,height:100};}
 setPointerCapture(){}
 scrollIntoView(){this.scrolled=true;}
 click(){this.onclick?.();}
}
const sent=[],root=new Node('html'),S={settings:{mods:{active:null,installed:[],wallpaper:true,sound:false}}};
const el=(...args)=>new Node(...args),btn=(text,onclick,cls)=>Object.assign(el('button',cls,text),{onclick});
const ctx=vm.createContext({icons:{},S,el,btn,document:{documentElement:root},page:()=>{const p=el('main'),h=el('header');p.append(h);return [p,h]},send:(cmd,p)=>sent.push({cmd,...p}),closeEasy(){},console,assert});
vm.runInContext(html.slice(html.indexOf('// VelMods ships'),html.indexOf('let draggingTab=null;')),ctx);
const run=s=>vm.runInContext(s,ctx);
for(const colour of ['#000000','#ffffff','#123456','#ff385c','#abcdee','#00ff00','#ff0000','#0000ff']){
 assert.equal(run(`(()=>{const {h,s,v}=hexToHsv('${colour}');return hsvToHex(h,s,v)})()`),colour);
}
assert.equal(run("accentHex('invalid')"),'#ff385c');
assert.equal(run("accentForeground('#ffffff')"),'#000000');
assert.equal(run("accentForeground('#000000')"),'#ffffff');
run("applyAccent('#12ABEF')");assert.equal(root.style['--accent'],'#12abef');
const picker=run("accentPicker('red',c=>send('accent_colour',{colour:c}))");
const [open,body]=picker.children;assert(body.hidden);open.click();assert(!body.hidden);
const [wheel,brightnessRow,row]=body.children,[hex,apply]=row.children;
hex.value='#f0d164';apply.click();assert.equal(sent.at(-1).colour,'#f0d164');
hex.value='bad';apply.click();assert(hex.reported);assert.equal(sent.at(-1).colour,'#f0d164');
const e={button:0,pointerId:1,clientX:100,clientY:50,preventDefault(){}};
wheel.onpointerdown(e);wheel.onpointerup(e);assert.match(sent.at(-1).colour,/^#[0-9a-f]{6}$/);
brightnessRow.children[1].value='0';brightnessRow.children[1].onchange();assert.equal(sent.at(-1).colour,'#000000');
// An explicit expansion choice survives rendering and persistence acknowledgements.
const restored=run("accentPicker('red',()=>{})");
assert(!restored.children[1].hidden,'open picker preserved after rerender');
restored.children[0].click();
assert(run("accentPicker('#12abef',()=>{})").children[1].hidden,'explicit collapse preserved');
const action=rust.slice(rust.indexOf('fn action(&mut self, cmd:Command)'),rust.indexOf('impl ApplicationHandler<Event> for App'));
const accentHandler=action.indexOf('Command::AccentColour{colour}=>');
const dismiss=action.indexOf('window.velocityDismissPopups');
assert(accentHandler>=0&&accentHandler<dismiss,'accent saved before native popup dismissal');
assert.match(action.slice(accentHandler,accentHandler+160),/self\.save\(\);self\.sync\(\);return;/);
{
 const easy=new Node('aside'),listeners={},winListeners={};let openWheel=true,dismissals=0;
 easy.querySelector=()=>openWheel?{}:null;easy.contains=()=>false;
 const q=vm.createContext({quickMode:'setup',$:()=>easy,document:{addEventListener:(k,f)=>listeners[k]=f},window:{addEventListener:(k,f)=>winListeners[k]=f},closeEasy:()=>dismissals++});
 vm.runInContext(html.slice(html.indexOf('function easyColourOpen()'),html.indexOf('let zoomTimer=null;')),q);
 listeners.pointerdown({target:{closest:()=>null}});winListeners.blur();assert.equal(dismissals,0,'outside click / blur leave expanded wheel open');
 openWheel=false;listeners.pointerdown({target:{closest:()=>null}});assert.equal(dismissals,1,'outside dismissal works after collapse');
}
const packs=run('velmods');assert.equal(packs.length,14);
for(const pack of packs){
 assert(rust.includes('"'+pack.id+'"=>Some("'+pack.accent+'")'));
 if(pack.image){const art=fs.readFileSync(path.join(__dirname,'../assets/velmods',pack.id+'.webp'));assert.equal(art.toString('ascii',0,4),'RIFF');assert.equal(art.toString('ascii',8,12),'WEBP');assert(rust.includes('/mods-art/'+pack.id+'.webp'));}
}
const hub=run('modsPage()'),[header,feature,prefs,detail,section]=hub.children,[heading,categories,grid]=section.children;
const nav=header.children[0],tools=heading.children[1],search=tools.children[0].children[1],sort=tools.children[1];
assert.equal(grid.children.length,14);assert(!feature.hidden);
categories.children.find(n=>n.textContent==='Gaming').click();assert.equal(grid.children.length,8);assert(feature.hidden);
categories.children.find(n=>n.textContent==='Racing').click();assert.equal(grid.children.length,3);
categories.children.find(n=>n.textContent==='All').click();
search.value='space galaxy';search.oninput();assert.equal(grid.children.length,1);assert(grid.children[0].children[0].attrs['aria-label'].includes('Star Voyager'));
search.value='';search.oninput();
sort.value='az';sort.onchange();assert.equal(grid.children[0].children[0].attrs['aria-label'],'View Abyssal Reef');
grid.children[0].children[0].click();assert(!detail.hidden);assert(detail.scrolled);assert.equal(detail.children[1].children[1].textContent,'Abyssal Reef');
detail.children[1].children.at(-1).children[0].click();assert.deepEqual(sent.at(-1),{cmd:'mod_activate',id:'abyssal-reef'});
nav.children[1].click();assert.equal(grid.children.length,1);assert.match(grid.children[0].children[0].textContent,/No matching installed/);
S.settings.mods={active:'glacier',installed:['glacier','blockhaven'],wallpaper:true,sound:false};
const installed=run('modsPage()'),installedGrid=installed.children.at(-1).children.at(-1);
assert.equal(installedGrid.children.length,2);
const installedCard=installedGrid.children.find(c=>c.children[0].attrs['aria-label']==='View Glacier');
assert(installedCard.children[1].children.at(-1).children[0].disabled);
installedCard.children[1].children.at(-1).children[2].click();assert.deepEqual(sent.at(-1),{cmd:'mod_remove',id:'glacier'});
S.settings.mods.active='blockhaven';S.settings.easy={wallpaper_dim:0,wallpaper_fit:'cover'};
const scene=new Node('div');ctx.scene=scene;assert(run('applyModWallpaper(scene)'));assert(scene.classList.contains('mod-wallpaper'));assert.equal(scene.style.backgroundImage,'url("/mods-art/blockhaven.webp")');
S.settings.easy.wallpaper_dim=50;assert(run('applyModWallpaper(scene)'));assert(scene.style.backgroundImage.startsWith('linear-gradient(rgba(0,0,0,0.5)'));
S.settings.mods.wallpaper=false;assert(!run('applyModWallpaper(scene)'));
run('velModsBlock()').click();assert.deepEqual(sent.at(-1),{cmd:'navigate',text:'velocity://mods'});
assert(html.includes('.window-resize[data-edge=n]{height:3px}'));
assert(html.includes('.tabs .tab{height:100%'));
assert(html.includes('.frame-maximized .tabsbar,.frame-fullscreen .tabsbar{padding-top:0}'));
console.log('VelMods, colour wheel and tab hit-area regression checks passed.');
