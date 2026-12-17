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
  querySelectorAll(selector){return [...this.all()].filter(el=>el.tag===selector||(selector.startsWith('.')&&el.classList?.contains(selector.slice(1))))}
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
  TextEncoder,ArrayBuffer,Uint8Array,DataView,btoa:s=>Buffer.from(s,"latin1").toString("base64"),atob:s=>Buffer.from(s,"base64").toString("latin1"),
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


// Real CAD buttons route through native IPC; no Blob URL download in Velocity.
denied=false;
const requests=[];
const host=ctx.velocityCad(()=>{},logo,(cmd,data)=>requests.push({cmd,...data}));
r=host.shadowRoot;
const respond=(result)=>host.velocityFileResult(requests.at(-1).request,result);
const clickChoice=label=>{
  const button=$('dialog').querySelector('.row').children.find(b=>b.querySelector('span').textContent===label);
  assert(button,'Missing dialog choice: '+label);button.click();
};
const original=stored[project];
$('save').click();
assert.equal(requests.at(-1).cmd,'cad_write');
assert.equal(requests.at(-1).kind,'project');
assert.deepEqual(JSON.parse(requests.at(-1).payload),JSON.parse(original));
assert($('save').disabled&&$('export').disabled&&$('open').disabled);
host.velocityFileResult(123456,{status:'saved',kind:'vcad',name:'wrong.vcad'});
assert($('save').disabled);
respond({status:'saved',kind:'vcad',name:'Bearing mount.vcad'});
assert.equal($('toast').textContent,'Project saved: Bearing mount.vcad');
assert(!$('save').disabled&&!$('export').disabled&&!$('open').disabled);
$('export').click();
assert.equal(requests.at(-1).kind,'stl');
const bytes=Buffer.from(requests.at(-1).payload,'base64');
assert.equal(bytes.subarray(0,Buffer.byteLength('Velocity CAD | millimetres')).toString(),'Velocity CAD | millimetres');
assert(bytes.length>16384);
assert.equal(bytes.length,84+50*bytes.readUInt32LE(80));
const K=ctx.velocitySolid();
assert.deepEqual(bytes,Buffer.from(K.stl(K.build(K.read(JSON.parse(original)).features))));
respond({status:'saved',kind:'stl',name:'Bearing mount.stl'});
assert.equal($('toast').textContent,'STL exported: Bearing mount.stl');
$('export').click();
respond({status:'error',message:'Could not save file: access denied'});
assert.equal($('toast').textContent,'Could not save file: access denied');
assert(!$('export').disabled);
assert.equal(stored[project],original);
$('open').click();assert.equal(requests.at(-1).cmd,'cad_open');
respond({status:'opened',project:{format:'velocity-cad-1',name:'Opened part',features:[]}});
assert($('dialog').open);clickChoice('Cancel');
assert.equal(stored[project],original);
$('open').click();respond({status:'opened',project:{format:'bad'}});
assert.equal($('toast').textContent,'Choose a Velocity CAD project.');
assert.equal(stored[project],original);
$('new').click();clickChoice('Save & replace');
respond({status:'cancelled'});
assert.equal(stored[project],original);
$('new').click();clickChoice('Save & replace');
respond({status:'error',message:'No space left'});
assert.equal(stored[project],original);
$('new').click();clickChoice('Save & replace');
respond({status:'saved',kind:'vcad',name:'Bearing mount.vcad'});
assert.equal(JSON.parse(stored[project]).name,'Untitled part');
assert($('export').disabled&&!$('save').disabled);
$('open').click();respond({status:'opened',project:JSON.parse(original)});
clickChoice('Replace');
assert.equal(stored[project],original);
assert(!$('export').disabled);
$('open').click();respond({status:'cancelled'});
assert.equal($('toast').textContent,'Open cancelled.');
assert.equal(stored[project],original);
console.log('CAD native project save, byte-exact STL export, open, error handling, cancellation and save-before-replace passed.');

// Imported model stays a mesh, with no fake editable features.
const modelBytes=Buffer.alloc(134);
modelBytes.write('Velocity CAD | millimetres');
modelBytes.writeUInt32LE(1,80);
[0,0,1,0,0,0,10,0,0,0,5,0].forEach((n,i)=>modelBytes.writeFloatLE(n,84+i*4));
const model={format:'velocity-cad-mesh-1',name:'Imported model',features:[],mesh:{source:'obj',color:'#589bfa',data:modelBytes.toString('base64')}};
$('open').click();respond({status:'opened',project:model});assert($('dialog').open);
clickChoice('Replace');
assert.equal(JSON.parse(stored[project]).format,'velocity-cad-mesh-1');
assert($('rect').disabled&&$('add').disabled&&$('cut').disabled);
assert(!$('export').disabled&&!$('save').disabled);
const mesh=K.projectMesh(K.read(model));
assert.equal(mesh.tris.length,1);
assert.deepEqual(Array.from(mesh.max),[10,5,0]);
assert.deepEqual(Array.from(mesh.min),[0,0,0]);
$('export').click();assert.deepEqual(Buffer.from(requests.at(-1).payload,'base64'),modelBytes);
respond({status:'saved',kind:'stl',name:'Imported model.stl'});
$('save').click();assert.deepEqual(JSON.parse(requests.at(-1).payload),model);
respond({status:'saved',kind:'vcad',name:'Imported model.vcad'});
r=open();assert($('rect').disabled&&!$('export').disabled);
r=host.shadowRoot;
$('new').click();clickChoice('Replace');
assert(!$('rect').disabled&&$('export').disabled);
$('open').click();respond({status:'opened',project:{...model,mesh:{...model.mesh,data:'A'.repeat(180)}}});
assert.equal($('toast').textContent,'Invalid mesh header.');
assert.equal(JSON.parse(stored[project]).format,'velocity-cad-1');
$('open').click();respond({status:'error',message:'Fusion archive conversion required. Export OBJ or STL.'});
assert($('dialog').open);assert.equal($('dialog').querySelector('h2').textContent,'Fusion archive requires conversion');clickChoice('OK');
console.log('Imported mesh dimensions, native project save and reopen, byte-exact STL, unsupported F3D guidance, and sketch guard passed.');
