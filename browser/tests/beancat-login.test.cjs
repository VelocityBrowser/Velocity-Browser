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
