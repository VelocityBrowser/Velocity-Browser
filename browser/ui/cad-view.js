// Orthographic software viewport. Depth and picking use the actual export mesh.
// This works even in WebView2 profiles with graphics acceleration turned off.
function velocityViewport(canvas, K, state, update) {
  'use strict';
  const ctx=canvas.getContext('2d',{alpha:false}), raster=document.createElement('canvas');
  const rc=raster.getContext('2d');
  const pi=Math.PI, clamp=(a,b,c)=>Math.min(c,Math.max(a,b));
  const dot=(v,u)=>v[0]*u[0]+v[1]*u[1]+v[2]*u[2];
  let yaw=0.56, pitch=0.64, centre=[0,0,0], scale=1, dx=0,dy=0, manual=false;
  let width=0,height=0, dpr=1, frame=0, moving=false, timer;
  let u,v,w, depth,picks,normals,pixels, rw=0,rh=0;
  function basis() {
    const a=Math.cos(yaw),b=Math.sin(yaw),c=Math.cos(pitch),d=Math.sin(pitch);
    u=[a,b,0]; v=[-b*d,a*d,c]; w=[b*c,-a*c,d];
  }
  function project(p) {
    const r=[p[0]-centre[0],p[1]-centre[1],p[2]-centre[2]];
    return [width/2+dx+dot(r,u)*scale,height/2+dy-dot(r,v)*scale,dot(r,w)];
  }
  function unproject(x,y,z=0) {
    const a=(x-width/2-dx)/scale, b=(height/2+dy-y)/scale;
    if(Math.abs(w[2])<1e-5) return null;
    const t=(z-centre[2]-b*v[2])/w[2];
    return [0,1].map(i=>centre[i]+u[i]*a+v[i]*b+w[i]*t);
  }
  function bounds() {
    const {min,max,tris}=state.mesh;
    centre=min.map((x,i)=>(x+max[i])/2);
    dx=dy=0;
    let mx=1,my=1;
    function include(p) {
      const r=p.map((x,i)=>x-centre[i]);
      mx=Math.max(mx,Math.abs(dot(r,u))); my=Math.max(my,Math.abs(dot(r,v)));
    }
    if(tris.length) for(const t of tris) {include(t.a);include(t.b);include(t.c);}
    else {include(min);include(max);include([-40,30,0]);include([40,-30,0]);}
    scale=clamp(state.project.mesh?1e-7:0.03,Math.min(width*0.36/mx,height*0.335/my),400);
    manual=false;
  }
  function view(name) {
    const angles={iso:[0.56,0.64],top:[0,pi/2],front:[0,0],right:[pi/2,0],back:[pi,0],left:[-pi/2,0],bottom:[0,-pi/2]};
    if(angles[name]) [yaw,pitch]=angles[name];
    basis();bounds();request();
  }
  function zoom(mult,x=width/2,y=height/2) {
    const next=clamp(state.project.mesh?1e-7:0.03,scale*mult,400), ratio=next/scale;
    dx=(dx+width/2-x)*ratio+x-width/2;dy=(dy+height/2-y)*ratio+y-height/2;
    scale=next;manual=true;request(true);
  }
  function orbit(a,b) {
    // Vertical mouse motion follows the corrected direction by default.
    // The preference only affects orbit; sketch coordinates and panning stay unchanged.
    yaw+=a*0.009;pitch=clamp(-pi/2,pitch+(state.invertY?b:-b)*0.009,pi/2);
    manual=true;basis();request(true);
  }
  function pan(a,b) {dx+=a;dy+=b;manual=true;request(true);}
  function grid() {
    const gradient=ctx.createLinearGradient(0,0,0,height);
    const dark=state.theme==='dark';
    gradient.addColorStop(0,dark?'#141a24':'#dee5f0');gradient.addColorStop(1,dark?'#252f3e':'#f4f7fb');
    ctx.fillStyle=gradient;ctx.fillRect(0,0,width,height);
    const raw=37/scale, decade=10**Math.floor(Math.log10(raw));
    const step=[1,2,5,10].find(n=>n*decade>=raw)*decade;
    update({step,scale,u,v,w});
    if(!state.grid || Math.abs(w[2])<0.06) return;
    const pts=[[0,0],[0,height],[width,0],[width,height]].map(p=>unproject(...p));
    for(let i=0;i<2;i++) {
      const low=Math.floor(Math.min(...pts.map(p=>p[i]))/step);
      const high=Math.ceil(Math.max(...pts.map(p=>p[i]))/step);
      const min=Math.min(...pts.map(p=>p[1-i])),max=Math.max(...pts.map(p=>p[1-i]));
      const pt=(n,m)=>project(i?[m,n,0]:[n,m,0]);
      ctx.lineWidth=1;
      for(let j=low;j<=high;j++) {
        ctx.strokeStyle=j===0?(i?(dark?'#ff82937d':'#de596759'):(dark?'#6bdec07d':'#2d998c59')):(j%5?(dark?'#92a8c42c':'#7b8da627'):(dark?'#92a8c451':'#7b8da646'));
        ctx.beginPath();ctx.moveTo(...pt(j*step,min));ctx.lineTo(...pt(j*step,max));ctx.stroke();
      }
    }
  }
  function solids() {
    const density=moving?Math.min(1,900/width):Math.min(2.2,dpr*1.55,Math.sqrt(3600000/(width*height)));
    const W=Math.max(1,Math.round(width*density)),H=Math.max(1,Math.round(height*density));
    if(rw!==W||rh!==H) {
      rw=raster.width=W;rh=raster.height=H;
      depth=new Float32Array(W*H);picks=new Int16Array(W*H);normals=new Uint32Array(W*H);pixels=rc.createImageData(W,H);
    }
    depth.fill(-Infinity);picks.fill(-1);pixels.data.fill(0);
    if(!state.mesh.tris.length) return;
    const rgba=pixels.data;
    const colours=(state.project.mesh?[state.project.mesh]:state.project.features).map(f=>[1,3,5].map(i=>parseInt(f.color.slice(i,i+2),16)));
    const point=p=>{const q=project(p);q[0]*=density;q[1]*=density;return q;};
    for(const {a,b,c,n:normalVector,id} of state.mesh.tris) {
      const originalFacing=dot(normalVector,w);
      if(state.project.mesh?Math.abs(originalFacing)<=1e-8:originalFacing<=1e-8)continue;
      const n=originalFacing<0?normalVector.map(x=>-x):normalVector,facing=Math.abs(originalFacing);
      const [x,y,z]=point(a),[bx,by,bz]=point(b),[cx,cy,cz]=point(c);
      const xmin=Math.max(0,Math.ceil(Math.min(x,bx,cx)-0.5)),xmax=Math.min(W-1,Math.floor(Math.max(x,bx,cx)-0.5));
      const ymin=Math.max(0,Math.ceil(Math.min(y,by,cy)-0.5)),ymax=Math.min(H-1,Math.floor(Math.max(y,by,cy)-0.5));
      if(xmax<xmin||ymax<ymin)continue;
      const ex=bx-x,ey=by-y,fx=cx-x,fy=cy-y,det=ex*fy-ey*fx;
      if(Math.abs(det)<1e-9)continue;
      const rgb=colours[id], side=dot(n,u),up=dot(n,v);
      const light=0.59+0.35*Math.max(0,up*0.6-side*0.625+facing*0.5)+0.1*n[2]+0.065*side;
      const gloss=46*Math.pow(Math.max(0,up*0.46-side*0.38+facing*0.801),12)+17*Math.pow(1-facing,3);
      const normal=(Math.round((n[0]+1)*100)<<16)|(Math.round((n[1]+1)*100)<<8)|Math.round((n[2]+1)*100);
      const bonus=state.selected===id?12:0;
      const red=rgb[0]*light+gloss+bonus,green=rgb[1]*light+gloss+bonus,blue=rgb[2]*light+gloss+bonus;
      for(let row=ymin;row<=ymax;row++) {
        const ry=row+0.5-y;
        for(let col=xmin;col<=xmax;col++) {
          const rx=col+0.5-x, s=(rx*fy-ry*fx)/det, t=(ry*ex-rx*ey)/det;
          if(s< -1e-7||t< -1e-7||s+t>1.0000001)continue;
          const k=row*W+col,d=z+(bz-z)*s+(cz-z)*t;
          if(depth[k]>=d) continue;
          depth[k]=d;picks[k]=id;normals[k]=normal;
          rgba[4*k]=red;rgba[4*k+1]=green;rgba[4*k+2]=blue;rgba[4*k+3]=255;
        }
      }
    }
    // Compare neighbouring samples to show silhouette and crease edges only.
    const threshold=4.5/(scale*density);
    for(let k=0;k<W*H;k++) {
      if(picks[k]===-1)continue;
      const n=normals[k];
      for(let i=0;i<4;i++) {
        const q=k+(i===0?-1:i===1?1:i===2?-W:W);
        const m=normals[q];
        if(depth[k]-depth[q]>threshold || ((i===1||i===3)&&n!==m&&(
          Math.abs((n>>16)-(m>>16))+Math.abs(((n>>8)&255)-((m>>8)&255))+Math.abs((n&255)-(m&255))>62))) {
          rgba[4*k]=26;rgba[4*k+1]=56;rgba[4*k+2]=94;break;
        }
      }
    }
    rc.putImageData(pixels,0,0);
    ctx.save();ctx.imageSmoothingQuality='high';
    if(!moving) {
      ctx.shadowBlur=20*dpr;ctx.shadowColor='rgba(32,51,84,.21)';ctx.shadowOffsetY=10*dpr;
    }
    ctx.drawImage(raster,0,0,width,height);ctx.restore();
  }
  function selection(f,sketch) {
    const poly=K.outline(f),z=f.z+(sketch?0:f.h);
    ctx.save();ctx.lineWidth=sketch?2:1.6;
    ctx.strokeStyle=f.op==='cut'?(state.theme==='dark'?'#ff8293':'#ee475b'):(state.theme==='dark'?'#83baff':'#1265df');ctx.fillStyle=f.op==='cut'?'#ee475b25':'#307cff23';
    function ring(z) {
      ctx.beginPath();
      for(const [x,y] of poly)ctx.lineTo(...project([x,y,z]));
      ctx.closePath();ctx.stroke();
    }
    if(!sketch) {ctx.setLineDash([4,4]);ring(f.z);ctx.setLineDash([]);}
    ring(z);ctx.fill();
    if(sketch){
      ctx.fillStyle=state.theme==='dark'?'#e9f1ff':'#172238';ctx.font='600 12px Segoe UI, sans-serif';ctx.textAlign='center';
      const pos=project([f.x,f.y,z]);
      ctx.fillText((f.kind==='circle'?'Ø '+f.w:f.w+' × '+f.d)+' mm',pos[0],pos[1]-f.d*scale/2-10);
    }
    ctx.restore();
  }
  function paint() {
    frame=0;
    const {clientWidth:W,clientHeight:H}=canvas;
    if(!W||!H) return;
    if(W!==width||H!==height||dpr!==Math.min(devicePixelRatio,2)) {
      width=W;height=H;dpr=Math.min(devicePixelRatio,2);
      canvas.width=Math.round(W*dpr);canvas.height=Math.round(H*dpr);
      if(!manual) bounds();
    }
    ctx.setTransform(dpr,0,0,dpr,0,0);grid();solids();
    const f=state.sketch||state.project.features[state.selected];
    if(f&&!f.hidden) selection(f,!!state.sketch);
  }
  function request(fast=false) {
    if(fast) {moving=true;clearTimeout(timer);timer=setTimeout(()=>{moving=false;request();},115);}
    if(!frame)frame=requestAnimationFrame(paint);
  }
  basis();
  new ResizeObserver(()=>request()).observe(canvas);
  return {view,orbit,pan,zoom,request,unproject,pick:(x,y)=>picks?.[Math.floor(y*rh/height)*rw+Math.floor(x*rw/width)]??-1};
}

