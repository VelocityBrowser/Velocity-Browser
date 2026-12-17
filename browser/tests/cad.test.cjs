'use strict';
const assert=require('node:assert/strict');
const K=require('../ui/cad-mesh.js')();
const sample=K.example();
const box={...sample.features[0],w:40,d:30,radius:0};
const cut={...box,w:10,d:8,op:'cut'};
const near=(x,y)=>assert.ok(Math.abs(x-y)<0.001,x+' should equal '+y);
function watertight(mesh) {
  const edges=new Map();
  let volume=0;
  for(const {a,b,c} of mesh.tris) {
    volume+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;
    for(const [p,q] of [[a,b],[b,c],[c,a]]) {
      if(!edges.delete(q+'|'+p)) {
        assert(!edges.has(p+'|'+q),'Duplicate outward edge');
        edges.set(p+'|'+q,true);
      }
    }
  }
  assert.equal(edges.size,0,'Open mesh');
  near(volume,mesh.volume);
  return mesh.volume;
}
near(watertight(K.build([box])),12000);
near(watertight(K.build([box,cut])),11200);
near(watertight(K.build([box,{...cut,hidden:true}])),12000);
near(watertight(K.build([box,{...cut,z:4,h:20}])),11520);
near(watertight(K.build([box,{...box,x:20}])),18000);
near(watertight(K.build([box,{...cut,angle:27}])),11200);
near(watertight(K.build([box,{...cut,x:20,angle:57}])),11600);
near(watertight(K.build([box,cut,{...cut,op:'add',z:5,h:5}])),11600);
const mesh=K.build(sample.features);
watertight(mesh);
assert.deepEqual(mesh.max,[50,36,32]);
for(const kind of K.kinds) watertight(K.build([box,{...cut,kind,angle:43,x:18}]));
const stl=K.stl(mesh);
assert.equal(stl.byteLength,84+50*mesh.tris.length);
assert.equal(new DataView(stl).getUint32(80,true),mesh.tris.length);
assert.throws(()=>K.stl(K.build([])));
assert.deepEqual(K.read(JSON.parse(JSON.stringify(sample))),sample);
for(const patch of [{w:NaN},{h:-5},{kind:'script'},{op:'bad'},{color:'url()'},{angle:1e9}]) {
  assert.throws(()=>K.read({...sample,features:[{...box,...patch}]}));
}
assert.throws(()=>K.read({...sample,features:Array(33).fill(box)}));
console.log('CAD mesh, dimensions, feature order, project validation and STL passed.');

// Exercise the actual shell bundle and the only outbound CAD action.
{
  const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
  const read=file=>fs.readFileSync(path.join(__dirname,'../ui/',file),'utf8');
  const html=read('index.html');
  const bundle=['cad-mesh.js','cad-view.js','cad.js'].map(read).join('\n');
  assert(!/<\/script/i.test(bundle));
  const shell=html.replace('/*__VELOCITY_CAD__*/',()=>bundle);
  for(const [,script] of shell.matchAll(/<script>([\s\S]*?)<\/script>/g))new vm.Script(script);
  const calls=[],scope={send:(command,{text})=>calls.push([command,text]),velocityLogoSource:'data:image/png;base64,iVBOR',velocityCad:(open,logo)=>({open,logo})};
  vm.runInNewContext(html.slice(html.indexOf('let cadWorkspace='),html.indexOf('icons.cad=')),scope);
  const page=scope.cadPage();
  assert.equal(scope.cadPage(),page);
  assert.equal(page.logo,scope.velocityLogoSource);
  assert.equal(calls.length,0);
  page.open();
  assert.deepEqual(calls,[['navigate','velocity://onshape']]);
  console.log('CAD shell syntax, workspace reuse and Onshape action passed.');
}
