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
 click(){this.onclick?.();}
}
const sent=[],root=new Node('html'),S={settings:{mods:{active:null,installed:[],wallpaper:true,sound:false}}};
const el=(...args)=>new Node(...args),btn=(text,onclick,cls)=>Object.assign(el('button',cls,text),{onclick});
const ctx=vm.createContext({icons:{},S,el,btn,document:{documentElement:root},page:()=>[el('main'),el('header')],send:(cmd,p)=>sent.push({cmd,...p}),closeEasy(){},console,assert});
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
const packs=run('velmods');assert.equal(packs.length,6);
for(const pack of packs)assert(rust.includes('"'+pack.id+'"=>Some("'+pack.accent+'")'));
const hub=run('modsPage()'),grid=hub.children.at(-1),controls=hub.children.at(-2);
assert.equal(grid.children.length,6);
const search=controls.children[1];search.value='glacier';search.oninput();assert.equal(grid.children.length,1);
const card=grid.children[0];card.children[1].children.at(-1).children[0].click();
assert.deepEqual(sent.at(-1),{cmd:'mod_activate',id:'glacier'});
search.value='';search.oninput();
controls.children[0].children[1].click();assert.equal(grid.children.length,1);assert.match(grid.children[0].textContent,/No installed/);
S.settings.mods={active:'glacier',installed:['glacier'],wallpaper:true,sound:false};
const installed=run('modsPage()'),installedCard=installed.children.at(-1).children[0];
assert(installedCard.children[1].children.at(-1).children[0].disabled);
installedCard.children[1].children.at(-1).children[1].click();assert.deepEqual(sent.at(-1),{cmd:'mod_remove',id:'glacier'});
const scene=new Node('div');ctx.scene=scene;assert(run('applyModWallpaper(scene)'));assert(scene.classList.contains('mod-wallpaper'));
S.settings.mods.wallpaper=false;assert(!run('applyModWallpaper(scene)'));
run('velModsBlock()').click();assert.deepEqual(sent.at(-1),{cmd:'navigate',text:'velocity://mods'});
assert(html.includes('.window-resize[data-edge=n]{height:3px}'));
assert(html.includes('.tabs .tab{height:100%'));
assert(html.includes('.frame-maximized .tabsbar,.frame-fullscreen .tabsbar{padding-top:0}'));
console.log('VelMods, colour wheel and tab hit-area regression checks passed.');
