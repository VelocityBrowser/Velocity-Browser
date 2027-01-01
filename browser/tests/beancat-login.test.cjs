const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
const rust=fs.readFileSync(path.join(__dirname,'../src/passwords.rs'),'utf8');
const source=rust.split('pub const FOCUS_JS:&str=r#"')[1].split('"#;')[0];
function harness({pathname='/signin',host='https://example.com',password=true}={}){
 const handlers={},messages=[];
 class Input{
  constructor(type,name,autocomplete=''){this.type=type;this.name=name;this.id=name;this.autocomplete=autocomplete;this.disabled=false;this.readOnly=false;this.form=null;}
  getAttribute(k){return k==='autocomplete'?this.autocomplete:null;}
  getClientRects(){return [1];}getBoundingClientRect(){return {left:100,right:300,top:100,bottom:140,width:200};}
 }
 const document={hidden:false,querySelectorAll:()=>password?[new Input('password','password','current-password')]:[],addEventListener:(n,f)=>handlers[n]=f};
 const window={ipc:{postMessage:s=>messages.push(JSON.parse(s))},addEventListener:(n,f)=>handlers[n]=f};window.top=window;
 vm.runInNewContext(source,{window,document,location:{protocol:'https:',origin:host,pathname,href:host+pathname},HTMLInputElement:Input,innerWidth:1000,innerHeight:800,URL,Date});
 return {messages,Input,click:(input,isTrusted=true)=>handlers.pointerdown({target:input,isTrusted}),scroll:()=>handlers.scroll()};
}
let x=harness();x.click(new x.Input('email','email'));assert.equal(x.messages[0].field,'username');assert.equal(x.messages[0].x,0.1);assert.equal(x.messages[0].y,0.175);
x.click(new x.Input('password','password','current-password'));assert.equal(x.messages[1].field,'password');x.scroll();assert.equal(x.messages[2].kind,'dismiss');
x=harness({pathname:'/newsletter',password:false});x.click(new x.Input('email','email'));assert.equal(x.messages.length,0);
x.click(new x.Input('password','confirm_password','new-password'));assert.equal(x.messages.length,0);
x.click(new x.Input('text','identifier','username'),false);assert.equal(x.messages.length,0);
x.click(new x.Input('text','identifier','username'));assert.equal(x.messages[0].field,'username');
x=harness();const cross=new x.Input('password','password');cross.form={action:'https://other.example/login'};x.click(cross);assert.equal(x.messages.length,0);
assert(html.includes('id="login-popup"'));assert(html.includes('id="bean-player"'));assert(html.includes("video.src='/media/beancat.mp4'"));assert(html.includes("media-src 'self' blob:"));assert(!html.includes("send('bean_cat_choose')"));
const clip=fs.readFileSync(path.join(__dirname,'../assets/beancat.mp4'));assert.equal(clip.length,2666678);
assert.equal(require('node:crypto').createHash('sha256').update(clip).digest('hex'),'a6ab1d36e0a5a4a89e17c3cfaea8e2dac0083c6be8547c661d4aebf942236c26');
assert.equal(clip.subarray(4,8).toString(),'ftyp');assert(html.includes('.toolbar #vault'));
console.log('BeanCat UI and login focus checks passed.');

// Settings search regression coverage.
{

const assert=require('node:assert/strict');
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
const code=html.slice(html.indexOf('// VelMods ships'),html.indexOf('let draggingTab=null;'))+html.slice(html.indexOf('const settingSections='),html.indexOf('function perf(){'))+html.slice(html.indexOf('const frameThemes='),html.indexOf("matchMedia('(prefers-color-scheme: light)').addEventListener"));
class Node{
 constructor(tag,cls='',text=''){this.tagName=tag.toUpperCase();this.cls=cls;this.children=[];this.textContent=text;this.dataset={};this.value='';this.classList={add:()=>{}};this.style={setProperty(){}};}
 append(...nodes){this.children.push(...nodes);} replaceChildren(){this.children=[];}
 setAttribute(){} setCustomValidity(){} focus(){} scrollIntoView(){this.scrolled=true;}
 querySelectorAll(q){const selectors=q.split(',');const found=[];for(const c of this.children){if(selectors.some(s=>s==='[data-setting-search]'?c.dataset.settingSearch!==undefined:s.startsWith('.')?c.cls.split(' ').includes(s.slice(1)):c.tagName.toLowerCase()===s))found.push(c);found.push(...c.querySelectorAll(q));}return found;}
 querySelector(q){return this.querySelectorAll(q)[0]||null;}click(){this.onclick?.();}
}
const el=(...args)=>new Node(...args),btn=(t,fn,c)=>{const n=el('button',c,t);n.onclick=fn;return n;};
const page=(t,d)=>{const p=el('div','page');p.append(el('h1','',t),el('p','',d));return [p];};
const surface=el('div'),commands=[],S={settings:{easy:{},control:{},accent:'red'},logins:[{site:'private.example',username:'private-user'}],default_browser:'default'};
const ctx={icons:{},el,btn,page,S,$:()=>surface,normalGlowSize:()=>70,send:(...args)=>commands.push(args),dialManager:()=>el('div','dial-manager'),transferPanel:()=>el('div','transfer-box'),updateDetails:p=>p.append(el('div','setting'),el('div','update-actions')),settingQuery:'',settingSection:'appearance'};
vm.createContext(ctx);vm.runInContext(code+'\nthis.root=settings();',ctx);
const root=ctx.root,search=root.querySelector('.settings-search'),main=root.querySelector('.settings-content');
const query=q=>{search.value=q;search.oninput();return main.querySelectorAll('.settings-result');};
const titles=rows=>rows.map(r=>r.children[0].children[0].textContent);
assert(titles(query('cursor light size')).includes('Cursor light size'));
assert(titles(query('COLOR MODE')).includes('Colour mode'));
assert(titles(query('background dimming')).includes('Background dimming'));
assert(titles(query('frost glass')).includes('Browser theme'));
assert(titles(query('interface animations')).includes('Interface animations'));
assert(titles(query('password autosave')).includes('Offer to save passwords'));
assert(titles(query('automatic updates')).includes('Automatic updates'));
assert(titles(query('block trackers')).includes('Block trackers'));
assert(titles(query('memory target')).includes('Velocity Control'));
assert(titles(query('import password')).includes('Import browser data'));
assert.equal(query('private-user').length,0);assert.equal(query('private.example').length,0);
assert.equal(query('xyznonexistent').length,0);
const target=query('cursor light size').find(r=>r.children[0].children[0].textContent==='Cursor light size');target.click();
assert.equal(ctx.settingSection,'appearance');assert.equal(search.value,'');assert(main.querySelectorAll('[data-setting-search]').find(n=>n.dataset.settingSearch==='Cursor light size').scrolled);
const t=query('automatic updates').find(r=>r.children[0].children[0].textContent==='Automatic updates');t.click();
assert.equal(ctx.settingSection,'updates');assert(main.querySelectorAll('[data-setting-search]').find(n=>n.dataset.settingSearch==='Automatic updates').scrolled);
assert.equal(commands.length,0,'searching must not send commands or change settings');
console.log('Settings search and navigation tests passed.');

}

// Tab-group UI behaviour: use the actual functions from the embedded shell.
{
const groupHtml=require('node:fs').readFileSync(require('node:path').join(__dirname,'../ui/index.html'),'utf8');
const groupFunctions=groupHtml.split('\n').filter(l=>/^(const groupColours|function tabGroups|function hideTabMenu|function positionTabMenu|function prepareTabMenu|function groupAction|function groupEditor|function chooseTabGroup|function tabMenu|function groupChip|function renderTabs|function closeNewTabs(?:KeepActive|Count)?\()/.test(l)).join('\n');
new Function("\nclass Node {\n constructor(tag,cls='',text=''){this.tag=tag;this.className=cls;this.textContent=text;this.children=[];this.attributes={};this.style={setProperty:()=>{}};this.scrollLeft=0;this.offsetWidth=250;this.offsetHeight=180;this.offsetLeft=0;this.offsetTop=0;this.classList={contains:c=>this.className.split(' ').includes(c),add:c=>{if(!this.className.split(' ').includes(c))this.className+=' '+c;},remove:c=>{this.className=this.className.split(' ').filter(x=>x!==c).join(' ');}};}\n append(...nodes){this.children.push(...nodes);}replaceChildren(...nodes){this.children=nodes;}setAttribute(k,v){this.attributes[k]=v;}focus(){}scrollIntoView(){}\n querySelectorAll(q){const out=[];for(const n of this.children){if(n.className?.split(' ').includes(q.slice(1)))out.push(n);if(n.querySelectorAll)out.push(...n.querySelectorAll(q));}return out;}\n querySelector(q){return this.querySelectorAll(q)[0]||null;}\n}\nconst el=(...a)=>new Node(...a),btn=(label,fn,cls='secondary')=>{let n=el('button',cls,label);n.onclick=fn;return n;};\nconst nodes={tabs:el('div'),new:el('button'),menu:el('div'),'bean-player':el('div','hidden')},$=id=>nodes[id],document={createTextNode:t=>el('text','',t),querySelector:()=>null},innerWidth=1000,innerHeight=800;\nconst HOME='velocity://newtab',lastActive=0,velocityMark='',siteMark=()=>{},faviconSource=()=>'',presetFavicon=()=>'',svg=()=>'',closeEasy=()=>{},closeMainMenu=()=>{},hideBox=()=>{},reportOverlay=()=>{};\nlet hoverCleanupCalls=0;const clearGlassTabHover=()=>{hoverCleanupCalls++;};\nlet draggingTab=null,dialEditorOpen=false;const messages=[],send=(cmd,data)=>messages.push({cmd,...data});const g={id:'g',name:'Work',colour:'blue',collapsed:false};const matchMedia=()=>({matches:false});let S={active:3,settings:{ui_animations:true},tabs:[{id:1,url:HOME,title:'One',group:g},{id:2,url:HOME,title:'Two',group:{...g}},{id:3,url:HOME,title:'Other'}]};\nconst evt={stopPropagation(){},preventDefault(){},dataTransfer:{},clientX:50,clientY:50};\n"+groupFunctions+'\n'+"\nconst ok=(v,m)=>{if(!v)throw Error(m);};\nrenderTabs();ok(hoverCleanupCalls===1,'render clears glass hover before replacing tabs');ok(nodes.tabs.querySelectorAll('.tab-group-chip').length===1,'one chip');ok(nodes.tabs.querySelectorAll('.tab').length===3,'expanded tabs');\nlet chip=nodes.tabs.querySelector('.tab-group-chip');chip.onclick();ok(messages.at(-1).cmd==='group_toggle','toggle');\nS.tabs[0].group.collapsed=S.tabs[1].group.collapsed=true;renderTabs();ok(nodes.tabs.querySelectorAll('.tab').length===1,'collapsed hides members');chip=nodes.tabs.querySelector('.tab-group-chip');ok(chip.children[1].textContent==='2','count');ok(chip.attributes['aria-expanded']==='false','accessibility');\ndraggingTab=3;chip.ondrop(evt);ok(messages.at(-1).cmd==='group_assign'&&messages.at(-1).id===3,'drop assign');\ngroupEditor(0,0,S.tabs[2],null);let editor=nodes.menu.children[0];editor.children[1].value='Gaming';editor.children[3].children[5].onclick(evt);editor.children[4].onclick();ok(messages.at(-1).cmd==='group_create'&&messages.at(-1).name==='Gaming'&&messages.at(-1).colour==='blue','create with selected colour');\ngroupEditor(0,0,null,g);editor=nodes.menu.children[0];editor.children[7].onclick(evt);ok(messages.at(-1).cmd==='group_ungroup','ungroup action');\nS.tabs[0].empty_new_tab=true;renderTabs();const cleanup=nodes.tabs.querySelector('.tab-cleanup');ok(!cleanup.hidden,'cleanup button visible with empty tabs');cleanup.onclick();ok(messages.at(-1).cmd==='close_new_tabs'&&!messages.at(-1).keep_active,'cleanup button invokes safe command');S.tabs[0].empty_new_tab=false;renderTabs();ok(nodes.tabs.querySelector('.tab-cleanup').hidden,'cleanup hidden without empty tabs');ok(hoverCleanupCalls===4,'every redraw clears glass hover');\n")();
console.log('Tab group UI checks passed.');
}

{
const html=require('node:fs').readFileSync(require('node:path').join(__dirname,'../ui/index.html'),'utf8');
const helpers=html.split('\n').filter(l=>/^function closeNewTabs(KeepActive|Count)?\(/.test(l)).join('\n');
new Function("let S={active:1,tabs:[{id:1,empty_new_tab:true},{id:2,empty_new_tab:true},{id:3,empty_new_tab:false}]},dialEditorOpen=false,beanOpen=false,query='',sent=[];const $=()=>({classList:{contains:()=>!beanOpen}}),document={querySelector:()=>({value:query})},hideTabMenu=()=>{},closeMainMenu=()=>{},send=(cmd,data)=>sent.push({cmd,...data});const check=(condition,msg)=>{if(!condition)throw Error(msg)};"+helpers+"check(closeNewTabsCount()===2,'two empty tabs');closeNewTabs();check(sent.at(-1).cmd==='close_new_tabs'&&!sent.at(-1).keep_active,'normal cleanup');query='draft';check(closeNewTabsCount()===1,'keep active draft');closeNewTabs();check(sent.at(-1).keep_active,'protect draft');query='';beanOpen=true;check(closeNewTabsKeepActive(),'protect active video');beanOpen=false;S.tabs=[{id:1,empty_new_tab:true},{id:2,empty_new_tab:true}];check(closeNewTabsCount()===1,'keep one empty tab');S.tabs=[{id:1,empty_new_tab:true}];check(closeNewTabsCount()===0,'single tab stays');S.tabs=[{id:1,empty_new_tab:false}];check(closeNewTabsCount()===0,'website stays');")();
console.log('Close new tabs checks passed.');
}

{
const html=require('node:fs').readFileSync(require('node:path').join(__dirname,'../ui/index.html'),'utf8');
const code=html.slice(html.indexOf('function installWindowFrame(){'),html.indexOf('installWindowFrame();'));
new Function("class N{constructor(){this.listeners={};this.attrs={};const c=new Set();this.classList={toggle:(k,v)=>v?c.add(k):c.delete(k),contains:k=>c.has(k)};this.dataset={};}addEventListener(k,f){this.listeners[k]=f;}setAttribute(k,v){this.attrs[k]=v;}}\nconst nodes=Object.fromEntries(['window-min','window-max','window-close','window-drag','window-brand-drag'].map(x=>[x,new N()]));const grips=['n','ne','e','se','s','sw','w','nw'].map(edge=>{const n=new N();n.dataset.edge=edge;return n;});const $=x=>nodes[x],document=new N(),window=new N();document.documentElement=new N();document.querySelectorAll=()=>grips;const messages=[],send=(cmd,args)=>messages.push({cmd,...args});const check=(v,m)=>{if(!v)throw Error(m);};"+code+"installWindowFrame();window.velocityWindowFrame({custom:true,maximized:false,fullscreen:false});check(document.documentElement.classList.contains('custom-frame'),'custom frame enabled');nodes['window-min'].onclick();check(messages.at(-1).cmd==='window_minimize','minimise');nodes['window-max'].onclick();check(messages.at(-1).cmd==='window_maximize','maximise');nodes['window-close'].onclick();check(messages.at(-1).cmd==='window_close','close');window.velocityWindowFrame({custom:true,maximized:true,fullscreen:false});check(nodes['window-max'].title==='Restore window','restore icon');let n=messages.length;grips[2].listeners.pointerdown({button:0,preventDefault(){}});check(messages.length===n,'no resize maximized');window.velocityWindowFrame({custom:true,maximized:false,fullscreen:false});grips[3].listeners.pointerdown({button:0,preventDefault(){}});check(messages.at(-1).cmd==='window_resize'&&messages.at(-1).edge==='se','resize');const pointer=(surface,overrides={})=>({target:{matches:selector=>selector.split(',').includes(surface)},button:0,buttons:1,pointerId:1,isPrimary:true,screenX:10,screenY:10,...overrides});for(const surface of ['.tabsbar','#tabs','#flow-strip','#window-drag','#window-brand-drag']){let before=messages.length;document.listeners.pointerdown(pointer(surface));document.listeners.pointermove(pointer(surface,{screenX:12}));check(messages.length===before,'below threshold');document.listeners.pointermove(pointer(surface,{screenX:20}));document.listeners.pointermove(pointer(surface,{screenX:30}));check(messages.length===before+1&&messages.at(-1).cmd==='window_drag','drag '+surface);document.listeners.pointerup(pointer(surface,{buttons:0}));document.listeners.dblclick(pointer(surface));check(messages.at(-1).cmd==='window_maximize','double click '+surface);}for(const surface of ['.tab','.close','.tab-group-chip','#new','#brand','#window-min','#window-max','#window-close','#address']){let before=messages.length;document.listeners.pointerdown(pointer(surface));document.listeners.pointermove(pointer(surface,{screenX:20}));document.listeners.dblclick(pointer(surface));check(messages.length===before,'control excluded '+surface);}for(const cancel of ['pointerup','pointercancel','dragstart']){let before=messages.length;document.listeners.pointerdown(pointer('#tabs'));document.listeners[cancel](pointer('#tabs',{buttons:0}));document.listeners.pointermove(pointer('#tabs',{screenX:20}));check(messages.length===before,'cancel '+cancel);}window.velocityWindowFrame({custom:true,maximized:false,fullscreen:true});let before=messages.length;document.listeners.pointerdown(pointer('#tabs'));document.listeners.pointermove(pointer('#tabs',{screenX:20}));document.listeners.dblclick(pointer('#tabs'));check(messages.length===before,'fullscreen guard');window.velocityWindowFrame({custom:false,maximized:false,fullscreen:false});check(!document.documentElement.classList.contains('custom-frame'),'native fallback');")();
console.log('Custom window frame checks passed.');
}

// Run the new appearance and VelMods checks in the existing Windows CI suite.
require('./velmods.test.cjs');
