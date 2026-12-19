const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
const rust=fs.readFileSync(path.join(__dirname,'../src/main.rs'),'utf8');
class Node {
 constructor(tag,cls='',text=''){this.tag=tag;this.children=[];this.textContent=text;this.attrs={};this.dataset={};this.value='';this.hidden=false;this.isConnected=true;this.paused=true;const c=new Set(cls.split(' '));this.classList={add:k=>c.add(k),contains:k=>c.has(k),toggle:(k,v)=>v?c.add(k):c.delete(k)};this.style={setProperty:(k,v)=>this.style[k]=v,removeProperty:k=>delete this.style[k]};}
 append(...nodes){for(const node of nodes){if(node.parent){node.parent.children=node.parent.children.filter(n=>n!==node);}node.parent=this;node.isConnected=true;this.children.push(node);}}
 contains(node){return this===node||this.children.some(child=>child.contains(node));}
 replaceChildren(){for(const node of this.children){node.parent=null;node.isConnected=false;}this.children=[];}
 remove(){if(this.parent)this.parent.children=this.parent.children.filter(n=>n!==this);this.parent=null;this.isConnected=false;}
 pause(){this.paused=true;} play(){this.paused=false;return Promise.resolve();} load(){this.loaded=true;} removeAttribute(k){delete this.attrs[k];if(k==='src')this.src='';}
 setAttribute(k,v){this.attrs[k]=v;}
 setCustomValidity(v){this.error=v;}
 reportValidity(){this.reported=true;}
 getBoundingClientRect(){return {left:0,top:0,width:100,height:100};}
 setPointerCapture(){}
 scrollIntoView(){this.scrolled=true;}
 click(){this.onclick?.();}
}
const sent=[],root=new Node('html'),S={settings:{mods:{catalogue:[],active:null,installed:[],wallpaper:true,sound:false}}};
const el=(...args)=>new Node(...args),btn=(text,onclick,cls)=>Object.assign(el('button',cls,text),{onclick});
const ctx=vm.createContext({icons:{},S,el,btn,document:{documentElement:root,body:new Node("body")},setTimeout,clearTimeout,page:()=>{const p=el('main'),h=el('header');p.append(h);return [p,h]},send:(cmd,p)=>sent.push({cmd,...p}),closeEasy(){},confirm:()=>true,console,assert});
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
const empty=run('modsPage()'),emptyGrid=empty.children.at(-1).children.at(-1);
assert.equal(emptyGrid.children.length,1);assert.match(emptyGrid.children[0].children[0].textContent,/library is empty/);
emptyGrid.children[0].children.at(-1).click();assert.deepEqual(sent.at(-1),{cmd:'mod_refresh'});
const ids=['aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa','bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb','cccccccc-cccc-4ccc-8ccc-cccccccccccc'];
S.settings.mods.catalogue=[
 {id:ids[0],source_id:'racing-test',name:'Racing Test',accent:'#fa385c',note:'Fast city',tag:'Gaming',tone:330},
 {id:ids[1],source_id:'space-test',name:'Space Test',accent:'#4488ff',note:'Galaxy and stars',tag:'Sci-fi',tone:440},
 {id:ids[2],source_id:'alpine-test',name:'Alpine Test',accent:'#48dd99',note:'Mountain flowers',tag:'Nature',tone:262}
];
assert.equal(run("modMedia('../state.json','video.mp4')"),'');
assert.equal(run("modMedia('aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa','../../state.json')"),'');
assert(!html.includes('/mods-art/'));assert(!rust.includes('assets/velmods/'));
const hub=run('modsPage()'),[header,feature,prefs,detail,section]=hub.children,[heading,categories,grid]=section.children;
const nav=header.children[0],tools=heading.children[1],search=tools.children[0].children[1],sort=tools.children[1];
assert.equal(grid.children.length,3);assert(!feature.hidden);
categories.children.find(n=>n.textContent==='Gaming').click();assert.equal(grid.children.length,1);assert(feature.hidden);
categories.children.find(n=>n.textContent==='All').click();
search.value='space galaxy';search.oninput();assert.equal(grid.children.length,1);assert(grid.children[0].children[0].attrs['aria-label'].includes('Space Test'));
search.value='';search.oninput();
sort.value='az';sort.onchange();assert.equal(grid.children[0].children[0].attrs['aria-label'],'View Alpine Test');
grid.children[0].children[0].click();assert(!detail.hidden);assert(detail.scrolled);assert.equal(detail.children[1].children[1].textContent,'Alpine Test');
detail.children[1].children.at(-1).children[0].click();assert.deepEqual(sent.at(-1),{cmd:'mod_activate',id:ids[2]});
detail.children[1].children.at(-1).children[1].click();assert(run('storePreviewVideo !== null'));assert(!run('storePreviewVideo.paused'));
nav.children[1].click();assert(run('storePreviewVideo===null'));assert.equal(grid.children.length,1);assert.match(grid.children[0].children[0].textContent,/No matching installed/);
S.settings.mods.active=ids[1];S.settings.mods.installed=[ids[1],ids[0]];
const installed=run('modsPage()'),installedGrid=installed.children.at(-1).children.at(-1);
assert.equal(installedGrid.children.length,2);
const installedCard=installedGrid.children.find(c=>c.children[0].attrs['aria-label']==='View Space Test');
assert(installedCard.children[1].children.at(-1).children[0].disabled);
installedCard.children[1].children.at(-1).children[2].click();assert.deepEqual(sent.at(-1),{cmd:'mod_remove',id:ids[1]});
S.settings.mods.wallpaper=false;
const reapply=run('modsPage()').children.at(-1).children.at(-1).children.find(c=>c.children[0].attrs['aria-label']==='View Space Test').children[1].children.at(-1).children[0];
assert.equal(reapply.textContent,'Apply wallpaper');assert(!reapply.disabled);reapply.click();assert.deepEqual(sent.at(-1),{cmd:'mod_activate',id:ids[1]});
S.settings.mods.wallpaper=true;S.settings.easy={wallpaper_dim:0,wallpaper_fit:'cover'};S.settings.wallpaper_image='aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa.gif';
const scene=new Node('div');ctx.scene=scene;assert(run('applyModWallpaper(scene)'));assert(scene.classList.contains('mod-wallpaper'));
assert.equal(scene.style.backgroundImage,'url("/mods-media/'+ids[1]+'/poster.webp")');
assert.equal(run('wallpaperVideo.src'),'/mods-media/'+ids[1]+'/video.mp4');assert.equal(scene.style['--mod-dim'],'0');
run('syncWallpaperPlayback()');assert(!run('wallpaperVideo.paused'));
// Native foreground is authoritative, even when the child WebView reports hidden.
ctx.document.hidden=false;
run('wallpaperWindowFocused=false;syncWallpaperPlayback()');assert(run('wallpaperVideo.paused'));
ctx.document.hidden=true;
run('wallpaperWindowFocused=true;syncWallpaperPlayback()');assert(!run('wallpaperVideo.paused'));
run('wallpaperWindowFocused=null;syncWallpaperPlayback()');assert(run('wallpaperVideo.paused'));
ctx.document.hidden=false;
run('wallpaperWindowFocused=true;syncWallpaperPlayback()');assert(!run('wallpaperVideo.paused'));
assert(rust.includes('GetForegroundWindow()'));
assert(rust.includes('GetAncestor(foreground, GA_ROOT)'));
assert(rust.includes('Event::WallpaperFocusPoll=>self.sync_wallpaper_focus()'));
assert(rust.includes('"wallpaper_window_active":self.wallpaper_is_active()'));
assert(!rust.includes('velocityWallpaperFocus(false)'));
ctx.firstVideo=scene.children[0];const again=new Node('div');ctx.recreated=again;
S.settings.easy.wallpaper_dim=50;S.settings.easy.wallpaper_fit='contain';assert(run('applyModWallpaper(recreated)'));assert(run('wallpaperVideo===firstVideo'));assert.equal(again.style['--mod-dim'],'0.5');assert.equal(again.children[0].style.objectFit,'contain');
S.settings.mods.live=false;assert(run('applyModWallpaper(scene)'));assert(run('wallpaperVideo===null'));assert.equal(scene.style.backgroundImage,'url("/mods-media/'+ids[1]+'/poster.webp")');S.settings.mods.live=true;S.settings.mods.wallpaper=false;assert(!run('applyModWallpaper(scene)'));assert(run('wallpaperVideo===null'));assert(ctx.firstVideo.paused);assert(ctx.firstVideo.loaded);assert.equal(ctx.firstVideo.src,'');
assert.equal(S.settings.wallpaper_image,'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa.gif');
assert(html.includes('if(!applyModWallpaper(scene))applyStartWallpaper(scene,S.settings.wallpaper_image,e)'));
assert(rust.includes('self.mods.wallpaper=true;'));
assert(html.includes("prepareWallpaperForScreen(k)"));
// Store application warms the selected video, and returning home reuses it.
S.settings.mods.wallpaper=true;S.settings.mods.live=true;S.settings.mods.active=ids[0];
run("prepareWallpaperForScreen('mods')");assert(run('wallpaperVideo.paused'));assert.equal(run('wallpaperVideo.preload'),'auto');
ctx.warmed=run('wallpaperVideo');assert(run('wallpaperCache.contains(wallpaperVideo)'));
run("applyModWallpaper(scene);syncWallpaperPlayback()");assert(run('wallpaperVideo===warmed'));assert(!run('wallpaperVideo.paused'));
run("prepareWallpaperForScreen('web')");assert(run('wallpaperVideo===warmed'));assert(run('wallpaperVideo.paused'));
run("applyModWallpaper(recreated);syncWallpaperPlayback()");assert(run('wallpaperVideo===warmed'));assert(!run('wallpaperVideo.paused'));
S.settings.mods.active=ids[2];run("prepareWallpaperForScreen('mods')");assert(run('wallpaperVideo!==warmed'));assert.equal(ctx.warmed.src,'');
S.settings.mods.live=false;run("prepareWallpaperForScreen('mods')");assert.equal(run('wallpaperVideo'),null);
run('velModsBlock()').click();assert.deepEqual(sent.at(-1),{cmd:'navigate',text:'velocity://mods'});
assert(html.includes('.window-resize[data-edge=n]{height:3px}'));
assert(html.includes('.tabs .tab{height:100%'));
assert(html.includes('.frame-maximized .tabsbar,.frame-fullscreen .tabsbar{padding-top:0}'));
console.log('VelMods, colour wheel and tab hit-area regression checks passed.');
