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
const code=html.slice(html.indexOf('const settingSections='),html.indexOf('function perf(){'));
class Node{
 constructor(tag,cls='',text=''){this.tagName=tag.toUpperCase();this.cls=cls;this.children=[];this.textContent=text;this.dataset={};this.value='';this.classList={add:()=>{}};}
 append(...nodes){this.children.push(...nodes);} replaceChildren(){this.children=[];}
 setAttribute(){} focus(){} scrollIntoView(){this.scrolled=true;}
 querySelectorAll(q){const selectors=q.split(',');const found=[];for(const c of this.children){if(selectors.some(s=>s==='[data-setting-search]'?c.dataset.settingSearch!==undefined:s.startsWith('.')?c.cls.split(' ').includes(s.slice(1)):c.tagName.toLowerCase()===s))found.push(c);found.push(...c.querySelectorAll(q));}return found;}
 querySelector(q){return this.querySelectorAll(q)[0]||null;}click(){this.onclick?.();}
}
const el=(...args)=>new Node(...args),btn=(t,fn,c)=>{const n=el('button',c,t);n.onclick=fn;return n;};
const page=(t,d)=>{const p=el('div','page');p.append(el('h1','',t),el('p','',d));return [p];};
const surface=el('div'),commands=[],S={settings:{easy:{},control:{},accent:'red'},logins:[{site:'private.example',username:'private-user'}],default_browser:'default'};
const ctx={el,btn,page,S,$:()=>surface,normalGlowSize:()=>70,send:(...args)=>commands.push(args),dialManager:()=>el('div','dial-manager'),transferPanel:()=>el('div','transfer-box'),updateDetails:p=>p.append(el('div','setting'),el('div','update-actions')),settingQuery:'',settingSection:'appearance'};
vm.createContext(ctx);vm.runInContext(code+'\nthis.root=settings();',ctx);
const root=ctx.root,search=root.querySelector('.settings-search'),main=root.querySelector('.settings-content');
const query=q=>{search.value=q;search.oninput();return main.querySelectorAll('.settings-result');};
const titles=rows=>rows.map(r=>r.children[0].children[0].textContent);
assert(titles(query('cursor light size')).includes('Cursor light size'));
assert(titles(query('COLOR MODE')).includes('Colour mode'));
assert(titles(query('background dimming')).includes('Background dimming'));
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
