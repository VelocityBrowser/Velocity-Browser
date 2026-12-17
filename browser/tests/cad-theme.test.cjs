// Run with node tests/cad-theme.test.cjs
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict');
class Element {
  constructor(tag){
    this.tag=tag;this.children=[];this.dataset={};this.style={};this.className='';this.textContent='';this.scrollTop=0;
    this.classList={
      add:k=>{if(!this.classList.contains(k))this.className+=' '+k},remove:k=>this.className=this.className.split(' ').filter(x=>x!==k).join(' '),
      contains:k=>this.className.split(' ').includes(k),toggle:(k,v)=>{if(v===undefined)v=!this.classList.contains(k);this.classList[v?'add':'remove'](k)}
    };
  }
  get lastElementChild(){return this.children.at(-1)}
  set innerHTML(s){
    if(this.tag!=='shadow')return;
    const stack=[this];
    for(const m of s.replace(/<style>[\s\S]*?<\/style>/g,'').matchAll(/<(\/?)(\w+)([^>]*)>/g)){
      if(m[1]){stack.pop();continue;}
      const el=make(m[2]);
      for(const a of m[3].matchAll(/([\w-]+)="([^"]*)"/g))el[a[1]==='class'?'className':a[1]]=a[2];
      stack.at(-1).append(el);if(!['input','img','path'].includes(m[2]))stack.push(el);
    }
  }
  append(...els){this.children.push(...els)}
  replaceChildren(...els){this.children=els}
  attachShadow(){return this.shadowRoot=new Element('shadow')}
  *all(){for(const e of this.children){yield e;if(e.all)yield*e.all()}}
  querySelectorAll(selector){return [...this.all()].filter(el=>el.tag===selector||el.classList?.contains(selector.slice(1)))}
  querySelector(selector){return this.querySelectorAll(selector)[0]}
  getElementById(id){return [...this.all()].find(el=>el.id===id)}
  setAttribute(k,v){this[k]=v}
  click(){if(!this.disabled)this.onclick?.()}
  focus(){} remove(){} addEventListener(k,f){this['on'+k]=f} scrollIntoView(){} showModal(){this.open=true} close(){this.open=false}
}
function make(tag){
  return new Element(tag);
}
const stored={},renderStates=[];
let denied=false;
const ctx=vm.createContext({document:{createElement:make},
  localStorage:{getItem:k=>stored[k],setItem:(k,v)=>{if(denied)throw Error('Storage denied');stored[k]=v}},
  requestAnimationFrame:()=>1,setTimeout:()=>1,clearTimeout(){},console,
  velocityViewport:(canvas,K,state)=>({request:()=>renderStates.push(state.theme),view(){},zoom(){}})
});
const read=name=>fs.readFileSync(path.join(__dirname,'../ui/',name+'.js'),'utf8');
vm.runInContext(read('cad-mesh')+'\n'+read('cad'),ctx);
const logo='data:image/png;base64,iVBOR';
const project='velocity.cad.project.v1',theme='velocity.cad.theme.v1';
const open=()=>ctx.velocityCad(()=>{},logo).shadowRoot;
const invert='velocity.cad.invert-y.v1';
let r=open(),$=id=>r.getElementById(id);
assert.equal($('studio').dataset.theme,'light');
assert.equal($('cadLogo').src,logo);
assert.equal($('cadLogo').hidden,false);
const draft=stored[project];
$('theme').click();
assert.equal($('studio').dataset.theme,'dark');
assert.equal($('theme').title,'Switch to light mode');
assert.equal(stored[theme],'dark');
assert.equal(stored[project],draft);
assert.equal(renderStates.at(-1),'dark');
r=open();
assert.equal($('studio').dataset.theme,'dark');
$('theme').click();
assert.equal($('studio').dataset.theme,'light');
assert.equal(stored[theme],'light');
assert.equal($('invertY').checked,false);
$('invertY').checked=true;$('invertY').onchange();
assert.equal(stored[invert],'true');
assert.equal(stored[project],draft);
r=open();assert.equal($('invertY').checked,true);
$('invertY').checked=false;$('invertY').onchange();
assert.equal(stored[invert],'false');
const select=$('select');
assert.equal(select.querySelector('span').textContent,'Sketch');
$('rect').click();assert($('rect').classList.contains('on'));
select.click();assert(select.classList.contains('on'));
assert.equal(stored[project],draft);
denied=true;
$('invertY').checked=true;$('invertY').onchange();
assert.equal(stored[invert],'false');
$('theme').click();
assert.equal($('studio').dataset.theme,'dark');
assert.equal(stored[project],draft);
assert.equal(renderStates.at(-1),'dark');
console.log('CAD logo, theme, invert Y, clickable Sketch label, preference persistence and project preservation passed.');
