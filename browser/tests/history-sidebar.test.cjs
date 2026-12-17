// Run with node tests/history-sidebar.test.cjs
const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),path=require('node:path');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
const source=(start,end)=>{
  const a=html.indexOf(start),b=html.indexOf(end,a);
  assert(a>=0&&b>a,start);
  return html.slice(a,b);
};
const messages=[],timers=new Set(),document={activeElement:null};
class Node {
  constructor(tag,cls='',text=''){
    this.tag=tag;this.cls=cls;this.textContent=text;this.children=[];this.attrs={};
    this.style={};this.classList={add(){},toggle(){}};
  }
  append(...items){this.children.push(...items)}
  replaceChildren(...items){this.children=items}
  setAttribute(k,v){this.attrs[k]=v}
  focus(){document.activeElement=this}
  click(){if(!this.disabled)this.onclick()}
}
const el=(...args)=>new Node(...args);
const sidebar=el('div'),surface=el('div');
let confirmed=false;
const entry=(index,title)=>({title,index,url:'https://example.test/?q='+index,key:String(index).padStart(64,'0')});
const S={settings:{sidebar:true},history_page:0,history_query:'',history_count:2,history_total:2,history_rows:[entry(8,'CAD'),entry(27,'Velocity')]};
const ctx=vm.createContext({
  document,el,S,mathIcon:'math',svg:name=>name,shortcutLogo(){},sidebarEditor(){},
  $:id=>({sidebar,surface})[id],confirm:()=>confirmed,
  btn:(text,onclick,cls)=>Object.assign(el('button',cls,text),{onclick}),
  send:(cmd,data)=>messages.push({cmd,...data}),
  setTimeout:fn=>{timers.add(fn);return fn},clearTimeout:fn=>timers.delete(fn)
});
vm.runInContext(source('function page(title,desc)','let settingSection='),ctx);
const view=ctx.historyPanel();view.focus();view.update();
const [head,bar,list,nav]=view.element.children,clear=head.children[1],input=bar.children[1];
assert.equal(document.activeElement,input);
assert.equal(list.children.length,2);
input.value='vel';input.oninput({});
input.value='velocity';input.oninput({});
assert.equal(timers.size,1);
[...timers][0]();
assert.deepEqual(messages.pop(),{cmd:'history_page',page:0,query:'velocity'});
S.history_query='vel';view.update();
assert.equal(input.value,'velocity');
S.history_query='velocity';S.history_rows=[entry(27,'Velocity')];S.history_total=1;view.update();
assert.equal(list.children.length,1);
const [open,remove]=list.children[0].children;
assert.equal(remove.textContent,'×');remove.click();
assert.deepEqual(messages.pop(),{cmd:'remove_history',index:27,key:entry(27).key});
assert.equal(messages.length,0);
S.history_rows=[];S.history_total=0;S.history_count=1;view.update();
assert.equal(input.value,'velocity');
assert.match(list.children[0].textContent,/No matching/);
clear.click();assert.equal(messages.length,0);
confirmed=true;clear.click();
assert.deepEqual(messages.pop(),{cmd:'clear_history'});
S.history_query='';S.history_rows=[entry(0,'Example')];S.history_count=101;S.history_total=101;view.update();
nav.children[2].click();
assert.deepEqual(messages.pop(),{cmd:'history_page',page:1,query:''});
input.value='pending';input.oninput({});view.dispose();assert.equal(timers.size,0);
vm.runInContext(source('const sidebarBuiltins=','const sidebarPresets=')+
  source('function side(){',"sidebar.classList.toggle('hidden',!S.settings.sidebar);}")+"sidebar.classList.toggle('hidden',!S.settings.sidebar);}",ctx);
S.sidebar_hidden=['download','reopen','cad','chatgpt','reader','math','link:mine'];
const sites=['YouTube','Netflix','Twitch','Spotify','Google','Discord','GitHub'];
S.sidebar_links=[...sites,'mine'].map(title=>({id:title,title,url:'https://example.test/'+title}));
ctx.side();
const shortcuts=()=>sidebar.children[0].children;
assert.deepEqual(shortcuts().filter(e=>e.tag==='button').map(e=>e.title),[
  'Start page','Bookmarks','History','Performance',...sites,'Add or remove sidebar tools'
]);
assert.equal(sidebar.children[1].title,'Settings');
assert.equal(sidebar.children[1].attrs['aria-label'],'Settings');
sidebar.children[1].click();assert.deepEqual(messages.pop(),{cmd:'panel',name:'settings'});
S.sidebar_hidden=['settings'];ctx.side();assert.equal(sidebar.children.length,1);
S.sidebar_hidden=[];ctx.side();
assert(shortcuts().some(e=>e.title==='mine'));
shortcuts().find(e=>e.title==='Velocity CAD').click();
assert.deepEqual(messages.pop(),{cmd:'navigate',text:'velocity://cad'});
console.log('History, individual removal, live filtering, pagination, confirmation and sidebar layout passed.');

// The light palette must apply to text and surfaces of native dropdowns.
assert.match(html,/\.setting select, \.secondary\{background:var\(--raised\);color:var\(--text\)/);
assert.match(html,/select option,select optgroup\{background:var\(--panel\);color:var\(--text\)/);
assert.match(html,/\.sidebar-scroll\{[^}]*overflow-y:auto/);
