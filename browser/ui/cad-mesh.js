// Velocity CAD: millimetre XY sketches, extruded along Z. No network or dependencies.
function velocitySolid() {
  'use strict';
  const limit = 32;
  const round = n => Math.round(n * 1e6) / 1e6;
  const unique = list => [...new Set(list.map(round))].sort((a,b) => a-b);
  const kinds = ['rect','circle','hex','slot'];
  const palette = ['#589bfa','#9caec6','#2ab99d','#ff9852','#a28bfa','#f2617e'];
  const check = (ok, reason) => { if (!ok) throw Error(reason); };
  function read(data) {
    const title = t => {
      check(typeof t === 'string' && t.trim().length && t.length <= 64 && !/[\x00-\x1f]/.test(t), 'Enter a name of 1–64 characters.');
      return t.trim();
    };
    if(data?.format==='velocity-cad-mesh-1') {
      const m=data.mesh;
      check(Array.isArray(data.features)&&!data.features.length&&m&&['obj','stl','ply','off'].includes(m.source)&&palette.includes(m.color),'Invalid imported mesh project.');
      check(typeof m.data==='string'&&m.data.length<=8000112&&m.data.length>=180,'Invalid imported mesh data.');
      return {format:data.format,name:title(data.name),features:[],mesh:{source:m.source,color:m.color,data:m.data}};
    }
    check(data?.format === 'velocity-cad-1' && Array.isArray(data.features), 'Choose a Velocity CAD project.');
    check(data.features.length <= limit, 'A part can have up to 32 features.');
    const features = data.features.map(f => {
      check(f && kinds.includes(f.kind) && ['add','cut'].includes(f.op) && palette.includes(f.color), 'Invalid sketch or material.');
      const number = (n, min, max) => {
        check(Number.isFinite(n) && n >= min && n <= max, 'Enter a number from '+min+' to '+max+' mm.');
        return Math.round(n * 100) / 100;
      };
      const w=number(f.w,0.1,1000), d=['circle','hex'].includes(f.kind)?w:number(f.d,0.1,1000);
      const radius=f.kind==='rect'?number(f.radius,0,Math.min(w,d)/2):0;
      return {name:title(f.name), kind:f.kind, op:f.op, color:f.color, hidden:f.hidden===true,
        x:number(f.x,-1000,1000), y:number(f.y,-1000,1000), z:number(f.z,-1000,1000),
        h:number(f.h,0.1,1000), w,d,radius, angle:number(f.angle,-360,360)};
    });
    return {format:data.format,name:title(data.name),features};
  }
  function example() {
    const part = (name,kind,x,y,z,w,d,h,radius=0,op='add') =>
      ({name,kind,op,x,y,z,w,d,h,radius,angle:0,color:palette[0]});
    return read({format:'velocity-cad-1', name:'Bearing mount', features:[
      part('Base plate','rect',0,0,0,100,72,10,10),
      part('Flange','circle',0,0,10,55,55,6),
      part('Bearing seat','circle',0,0,16,43,43,16),
      part('Centre bore','circle',0,0,0,27,27,32,0,'cut'),
      ...[[-36,-23],[36,-23],[36,23],[-36,23]].map(([x,y],i)=>part('Bolt hole '+(i+1),'circle',x,y,0,10,10,10,0,'cut'))
    ]});
  }
  function outline(f) {
    const hw=f.w/2, hd=f.d/2, t=f.angle*Math.PI/180, c=Math.cos(t), s=Math.sin(t);
    const points=[];
    function push(x,y) {
      const p=[round(f.x+c*x-s*y),round(f.y+s*x+c*y)];
      if (String(p)!==String(points.at(-1))) points.push(p);
    }
    if (['hex','circle'].includes(f.kind)) {
      const count=f.kind==='hex'?6:64;
      for(let i=0;i<count;i++) push(hw*Math.cos(i*2*Math.PI/count),hw*Math.sin(i*2*Math.PI/count));
    } else {
      const r=f.kind==='slot'?Math.min(hw,hd):f.radius;
      for(let j=0;j<4;j++) {
        const x=(j===0||j===3?1:-1)*(hw-r), y=(j<2?1:-1)*(hd-r);
        if(!r) push(x,y);
        else for(let i=0;i<=12;i++) {
          const a=(j+i/12)*Math.PI/2;
          push(x+r*Math.cos(a),y+r*Math.sin(a));
        }
      }
    }
    if(String(points[0])===String(points.at(-1))) points.pop();
    return points;
  }

  // Slice at every vertex and crossing. Each resulting trapezoid has a single
  // set of covering sketches. Share split points across neighbouring slices so
  // exported top, bottom and side triangles meet exactly, even around bores.
  function build(features) {
    const edges=[], xs=[], zs=[];
    features.forEach((f,id)=>{
      if(f.hidden) return;
      const poly=outline(f);
      zs.push(f.z,f.z+f.h);
      poly.forEach((p,i)=>{
        let q=poly[(i+1)%poly.length];
        xs.push(p[0]);
        if(p[0]===q[0]) return;
        if(p[0]>q[0]) [p,q]=[q,p];
        const slope=(q[1]-p[1])/(q[0]-p[0]);
        edges.push({id,lo:p[0],hi:q[0],slope,at:x=>p[1]+slope*(x-p[0])});
      });
    });
    const X=unique(xs), Z=unique(zs);
    for(let i=0;i<edges.length;i++) for(let j=0;j<i;j++) {
      const a=edges[i],b=edges[j];
      if(a.id===b.id || a.slope===b.slope) continue;
      const lo=Math.max(a.lo,b.lo), hi=Math.min(a.hi,b.hi);
      if(hi<=lo) continue;
      const x=lo+(b.at(lo)-a.at(lo))/(a.slope-b.slope);
      if(x>lo+1e-8 && x<hi-1e-8) X.push(x);
    }
    // Do not round crossing positions before evaluating steep edges.
    X.sort((a,b)=>a-b);
    const cuts=X.filter((x,i)=>!i||x-X[i-1]>1e-8);
    check(cuts.length<=4200,'Too many intersections. Simplify the sketch.');
    const ys=cuts.map(x=>unique(edges.filter(e=>x>=e.lo-1e-9&&x<=e.hi+1e-9).map(e=>e.at(x))));
    const zOrder=Z.slice(1).map((z,k)=>features.map((f,i)=>
      f.z<z-1e-7 && f.z+f.h>Z[k]+1e-7 ? i : -1).filter(i=>i!==-1).reverse());
    const tris=[], walls=new Map();
    let volume=0,work=0;
    const min=[Infinity,Infinity,Infinity],max=min.map(v=>-v);
    function tri(a,b,c,id) {
      check(tris.length<120000,'Part is too complex. Try fewer intersecting features.');
      const x=b[0]-a[0],y=b[1]-a[1],z=b[2]-a[2],u=c[0]-a[0],v=c[1]-a[1],w=c[2]-a[2];
      const n=[y*w-z*v,z*u-x*w,x*v-y*u], len=Math.hypot(...n);
      if(len<1e-13) return;
      for(let j=0;j<3;j++) {
        min[j]=Math.min(min[j],a[j],b[j],c[j]); max[j]=Math.max(max[j],a[j],b[j],c[j]);
        n[j]/=len;
      }
      tris.push({a,b,c,n,id});
    }
    for(let i=1;i<cuts.length;i++) {
      const lo=cuts[i-1],hi=cuts[i],mid=(lo+hi)/2;
      const left=round(lo),right=round(hi);
      if(right<=left) continue;
      const lines=edges.filter(e=>mid>e.lo&&mid<e.hi).sort((a,b)=>a.at(mid)-b.at(mid));
      const inside=new Set();
      for(let j=1;j<lines.length;j++) {
        const a=lines[j-1],b=lines[j];
        if(inside.has(a.id)) inside.delete(a.id); else inside.add(a.id);
        if(!inside.size||b.at(mid)-a.at(mid)<1e-9) continue;
        work+=zOrder.length;
        check(work<160000,'Too many overlapping sketches. Simplify this part.');
        const ids=zOrder.map(order=>order.find(id=>inside.has(id)));
        const solid=ids.map(id=>id!==undefined&&features[id].op==='add');
        if(!solid.includes(true)) continue;
        const p=round(a.at(lo)),q=round(a.at(hi)),r=round(b.at(hi)),s=round(b.at(lo));
        if(q>=r&&p>=s) continue;
        const loop=[[left,p],[right,q]];
        if(r>q) loop.push(...ys[i].filter(y=>y>q&&y<r).map(y=>[right,y]),[right,r]);
        if(s>p) loop.push([left,s],...ys[i-1].filter(y=>y>p&&y<s).reverse().map(y=>[left,y]));
        const area=(right-left)*(r-q+s-p)/2;
        const centre=[(left+right)/2,(p+q+r+s)/4];
        for(let k=0;k<solid.length;k++) {
          if(!solid[k]) continue;
          const id=ids[k], z=Z[k], top=Z[k+1];
          volume+=area*(top-z);
          for(let m=0;m<loop.length;m++) {
            const u=loop[m],v=loop[(m+1)%loop.length];
            if(!solid[k-1]) tri([...centre,z],[...v,z],[...u,z],id);
            if(!solid[k+1]) tri([...centre,top],[...u,top],[...v,top],id);
            if(!walls.delete(k+'|'+v+'|'+u)) walls.set(k+'|'+u+'|'+v,{u,v,z,top,id});
          }
        }
      }
    }
    for(const {u,v,z,top,id} of walls.values()) {
      tri([...u,z],[...v,z],[...v,top],id);
      tri([...u,z],[...v,top],[...u,top],id);
    }
    return {tris,volume,min:tris.length?min:[-40,-30,0],max:tris.length?max:[40,30,0]};
  }
  // A mesh project stores compact binary geometry, not fabricated sketch history.
  // Validate again in the renderer: opened .vcad files are untrusted data.
  function projectMesh(project) {
    if(project.format!=='velocity-cad-mesh-1')return build(project.features);
    const data=atob(project.mesh.data),bytes=new Uint8Array(data.length);
    for(let i=0;i<data.length;i++)bytes[i]=data.charCodeAt(i);
    check(bytes.length>=134&&data.startsWith('Velocity CAD | millimetres'),'Invalid mesh header.');
    const dv=new DataView(bytes.buffer),count=dv.getUint32(80,true);
    check(count>0&&count<=120000&&bytes.length===84+count*50,'Invalid mesh triangle count.');
    const tris=[],min=[Infinity,Infinity,Infinity],max=min.map(x=>-x);
    for(let pos=84;pos<bytes.length;pos+=50) {
      const points=[12,24,36].map(offset=>[0,4,8].map(i=>dv.getFloat32(pos+offset+i,true)));
      check(points.flat().every(x=>Number.isFinite(x)&&Math.abs(x)<=1e7),'Invalid mesh coordinate.');
      const [a,b,c]=points,x=b[0]-a[0],y=b[1]-a[1],z=b[2]-a[2],u=c[0]-a[0],v=c[1]-a[1],w=c[2]-a[2];
      const n=[y*w-z*v,z*u-x*w,x*v-y*u],len=Math.hypot(...n);
      if(!len)continue;
      for(let j=0;j<3;j++) {
        min[j]=Math.min(min[j],a[j],b[j],c[j]);max[j]=Math.max(max[j],a[j],b[j],c[j]);n[j]/=len;
      }
      tris.push({a,b,c,n,id:0});
    }
    check(tris.length>0,'The imported mesh contains no usable triangles.');
    return {tris,min,max,volume:null};
  }
  // STL has no unit metadata. Coordinates are always in millimetres.
  function stl(mesh) {
    check(mesh.tris.length,'Create a solid before exporting.');
    const buf=new ArrayBuffer(84+mesh.tris.length*50), dv=new DataView(buf);
    new Uint8Array(buf).set(new TextEncoder().encode('Velocity CAD | millimetres'));
    dv.setUint32(80,mesh.tris.length,true);
    let pos=84;
    for(const {a,b,c,n} of mesh.tris) {
      for(const value of [...n,...a,...b,...c]) {dv.setFloat32(pos,value,true);pos+=4;}
      pos+=2;
    }
    return buf;
  }
  return {read,build,projectMesh,example,outline,stl,kinds,palette,limit};
}
if(typeof module!=='undefined' && module.exports) module.exports=velocitySolid;

