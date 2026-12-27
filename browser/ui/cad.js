// One persistent workspace per Velocity window. Project names are always text.
// File operations use a trusted shell bridge; standalone previews can download.
function velocityCad(openOnshape, logoSource, fileBridge) {
  'use strict';
  const host=document.createElement('div');
  host.style.cssText='height:100%;width:100%;position:relative;overflow:hidden;container-type:inline-size';
  const root=host.attachShadow({mode:'open'});
  const $=id=>root.getElementById(id);
  const paths={
    new:'M12 5v14M5 12h14',open:'M3 18V5h7l2 3h8v3M3 19l3-8h16l-3 8z',
    save:'M4 3h13l4 4v14H3V3zM7 3v6h9V3M7 21v-8h10v8',
    out:'M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5',external:'M7 17 19 5M8 5h11v11M15 14v6H4V9h6',
    undo:'M9 5 3 10l6 5M4 10h10q6 0 6 7v1',redo:'M15 5l6 5-6 5m5-5H10q-6 0-6 7v1',
    select:'m5 3 15 10-7 1-4 7z',rect:'M3 5h18v14H3zM2 4h2v2H2zm18 14h2v2h-2z',
    circle:'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M10 12h4m-2-2v4',
    slot:'M8 6h8a6 6 0 0 1 0 12H8A6 6 0 0 1 8 6zm0 6h.1m8 0h.1',
    hex:'M7 3h10l5 9-5 9H7l-5-9z',
    add:'m3 9 9-5 9 5v9l-9 4-9-4zM3 9l9 5 9-5m-9 5v8M12 1v9m-3-3 3 3 3-3',
    cut:'M3 6h18v12H3zM8 6v5q4 4 8 0V6M5 18v3h14v-3',
    cube:'M3 7 12 2l9 5v10l-9 5-9-5zM3 7l9 5 9-5m-9 5v10',
    fit:'M3 9V3h6m6 0h6v6m0 6v6h-6m-6 0H3v-6M9 9h6v6H9z',minus:'M5 12h14',
    grid:'M3 3h18v18H3zM9 3v18m6-18v18M3 9h18M3 15h18',
    tree:'m2 7 10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5',
    eye:'M2 12Q12-3 22 12 12 27 2 12zm13 0a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
    hidden:'m3 3 18 18M2 12q4-7 7-6m5 0q5 1 8 6l-2 3m-4 3q-7 4-14-6',
    remove:'M4 6h16M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7',
    copy:'M8 8h12v13H8zM4 16V3h12',close:'m6 6 12 12M6 18 18 6',
    check:'M4 12l5 5L20 6',settings:'M4 6h5m4 0h7M4 12h10m4 0h2M4 18h3m4 0h9M9 4v4m7 2v4M9 16v4',
    help:'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M9 9a3 3 0 1 1 5 2q-2 1-2 3m0 3v.1',
    file:'M6 3h8l5 5v13H5V3zM14 3v6h5M9 13h6m-6 4h5',
    sun:'M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.4 1.4m11.2 11.2L19 19M5 19l1.4-1.4M17.6 6.4 19 5M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0',moon:'M20.9 14.3A9 9 0 0 1 9.7 3.1 9 9 0 1 0 20.9 14.3z',
    up:'M12 20V4m-6 6 6-6 6 6',down:'M12 4v16m-6-6 6 6 6-6'
  };
  const icon=k=>'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="'+paths[k]+'"/></svg>';
  root.innerHTML=`
  <style>
    :host{display:block;contain:layout paint;isolation:isolate}
    *{box-sizing:border-box} [hidden]{display:none!important}
    #studio{height:100%;display:flex;flex-direction:column;font:13px/1.4 "Segoe UI",system-ui,sans-serif;color-scheme:light;background:var(--base);color:var(--ink);
      --base:#f9fafc;--panel:#ffffff;--input:#ffffff;--line:#dce1eb;--ink:#263448;--dim:#677488;--blue:#1962d5;--solid-blue:#1962d5;--hover:#e8edf5;--soft:#edf1f7;--active:#e2edff;--active-ink:#155bc1;--danger:#b82440;--float:#fffffffa;--float-line:#cbd4e3;--shadow:#213b6015}
    #studio[data-theme="dark"]{color-scheme:dark;--base:#1c212b;--panel:#232a36;--input:#191f29;--line:#3a4557;--ink:#e6edf7;--dim:#a7b3c5;--blue:#8eb8ff;--solid-blue:#245db4;--hover:#344052;--soft:#1a202b;--active:#324c74;--active-ink:#c3dcff;--danger:#ff9ba8;--float:#232a36fa;--float-line:#46536a;--shadow:#0005}
    /* Inherited browser materials; Classic keeps CAD's independent original palette.
       The CAD light/dark toggle and model viewport remain independent. */
    #studio{--base:var(--material-light-bg,#f9fafc);--panel:var(--material-light-panel,#fff);--input:var(--material-light-panel,#fff);--line:var(--material-light-line,#dce1eb);--ink:var(--material-light-text,#263448);--dim:var(--material-light-muted,#677488);--hover:var(--material-light-raised,#e8edf5);--soft:var(--material-light-bg,#edf1f7);--float:var(--material-light-panel,#fffffffa);--float-line:var(--material-light-line,#cbd4e3)}
    #studio[data-theme="dark"]{--base:var(--material-dark-bg,#1c212b);--panel:var(--material-dark-panel,#232a36);--input:var(--material-dark-bg,#191f29);--line:var(--material-dark-line,#3a4557);--ink:var(--material-dark-text,#e6edf7);--dim:var(--material-dark-muted,#a7b3c5);--hover:var(--material-dark-raised,#344052);--soft:var(--material-dark-bg,#1a202b);--float:var(--material-dark-panel,#232a36fa);--float-line:var(--material-dark-line,#46536a)}
    h2,h3,p{margin:0}h2{font-size:15px;letter-spacing:-.2px}h3{font-size:12px;font-weight:600}p{color:var(--dim);line-height:1.55}
    svg{width:17px;height:17px;fill:none;stroke:currentColor;stroke-width:1.7;stroke-linecap:round;stroke-linejoin:round;flex:none}
    button,input,select{font:inherit;color:inherit;min-width:0}button{display:inline-flex;align-items:center;justify-content:center;gap:7px;border:0;white-space:nowrap;background:none;padding:0 9px;border-radius:6px;cursor:pointer;height:32px;font-weight:500;flex-shrink:0}
    button:hover{background:var(--hover)}button:disabled{opacity:.35;cursor:default}button.on{color:var(--active-ink);background:var(--active)}button.primary{background:var(--solid-blue);color:white}button.primary:hover{background:#164ea9}
    input,select{background:var(--input);border:1px solid var(--line);border-radius:5px;height:32px;padding:0 8px;width:100%;font-variant-numeric:tabular-nums}
    input:focus-visible,button:focus-visible,select:focus-visible{outline:2px solid #578ef1;outline-offset:1px}
    header,nav,footer,.row,.tools,.section,.dock,.brand,.field,.group{display:flex;align-items:center}
    .flex{flex:1;min-width:0}.row{gap:6px}.sep{width:1px;height:20px;background:var(--line);flex:none;margin:0 6px}
    header{background:var(--material-sheen,none),var(--material-dark-panel,#1b2230);color:var(--material-dark-text,#f9fbff);gap:5px;padding:0 14px;height:54px;flex:none}
    .brand{font-size:16px;font-weight:650;gap:8px;letter-spacing:-.45px;white-space:nowrap}
    .brand img{width:27px;height:27px;object-fit:contain;flex:none;filter:var(--logo-filter,none)}
    header .sep{background:#ffffff30;margin:0 10px}
    header button:hover{background:#ffffff18}header #onshape{background:#f2f6ff;color:#192d4c;padding:0 12px;margin-left:4px;font-weight:600}
    header #onshape:hover{background:#d9e8ff}header #export{background:#334156}header #theme{width:33px;padding:0;border:1px solid #ffffff30}
    #project{width:clamp(105px,15cqw,230px);text-overflow:ellipsis;background:transparent;border:1px solid transparent;font-weight:500;color:white}
    #project:hover,#project:focus{border-color:#64738b}
    #saved{display:inline-flex;align-items:center;gap:4px;color:#adb9ce;font-size:11px;white-space:nowrap}
    #saved svg{width:14px;color:#6ddcb7}
    nav{height:49px;gap:2px;background:var(--material-sheen,none),var(--panel);padding:0 11px;border-bottom:1px solid var(--line);flex:none;overflow-x:auto;scrollbar-width:thin}
    nav button{height:33px}nav .shape svg{color:var(--blue)}#select span{font-weight:600;font-size:11px;text-transform:uppercase;letter-spacing:.7px}
    main{display:flex;min-height:0;flex:1;position:relative;overflow:hidden}
    aside{width:clamp(200px,17cqw,260px);background:var(--material-sheen,none),var(--panel);overflow:auto;scrollbar-width:thin;flex:none;z-index:2;display:flex;flex-direction:column}
    #tree{border-right:1px solid var(--line)}#inspector{border-left:1px solid var(--line);width:clamp(234px,19cqw,285px)}
    aside .section{padding:15px 16px;justify-content:space-between;gap:6px;border-bottom:1px solid var(--line);min-height:50px}
    .count{display:inline-flex;padding:1px 7px;font-size:11px;color:var(--dim);border-radius:5px;background:var(--soft)}
    .muted{color:var(--dim);font-size:12px}.small{font-size:11px;color:var(--dim)}
    #features{padding:8px 7px;overflow:auto;flex:1;scrollbar-width:thin}
    .feature{display:flex;align-items:center;height:37px;border-radius:6px;margin:1px 0}
    .feature:hover{background:var(--hover)}.feature.on{background:var(--active);color:var(--active-ink)}.feature.off{color:var(--dim)}
    .feature button{height:100%;font-weight:400}.feature button:first-child{flex:1;justify-content:flex-start;gap:9px;overflow:hidden}
    .feature button:first-child span{overflow:hidden;text-overflow:ellipsis}.feature button:first-child svg{color:var(--blue);width:16px}
    .feature.cut button:first-child svg{color:var(--danger)}.feature button:last-child{color:var(--dim);padding:0 7px}.feature button:last-child svg{width:15px}
    .feature button:hover{background:var(--hover)}
    #tree .foot{padding:12px;border-top:1px solid var(--line);display:flex;align-items:center;gap:9px;font-weight:500}
    .foot svg{color:var(--blue)}
    .block{padding:15px 16px;border-bottom:1px solid var(--line);display:grid;gap:11px}
    .block p{font-size:12px}.block .row{justify-content:space-between}
    .block .value{font-variant-numeric:tabular-nums;font-size:13px;font-weight:500}
    .field{gap:8px;justify-content:space-between;color:var(--dim);font-size:12px}
    .field input{width:52%;color:var(--ink);text-align:right;font-size:13px}
    .group{padding:3px;background:var(--soft);border-radius:8px;gap:2px}.group button{flex:1;height:28px;padding:0 5px;font-size:12px}
    .group button.on{background:var(--panel);box-shadow:0 1px 4px var(--shadow)}.group button.on.cut{color:var(--danger)}
    .swatches{display:flex;gap:10px;flex-wrap:wrap;padding:2px}
    .swatches button{width:22px;height:22px;padding:0;border-radius:50%;box-shadow:inset 0 0 0 1px #142b431a}
    .swatches button.on{outline:2px solid var(--ink);outline-offset:2px}
    .danger{color:var(--danger)}.wide{width:100%}.outlined{border:1px solid var(--line)}
    #stage{position:relative;flex:1;min-width:0;user-select:none;overflow:hidden}
    canvas{position:absolute;inset:0;display:block;width:100%;height:100%;touch-action:none;cursor:grab;outline:none}
    canvas:active{cursor:grabbing}canvas.drawing{cursor:crosshair}
    .dock,#orientation,#hint{position:absolute;border:1px solid var(--float-line);background:var(--float);box-shadow:0 3px 12px var(--shadow);border-radius:9px}
    .dock{bottom:20px;left:50%;transform:translateX(-50%);padding:4px;gap:1px}
    .dock button{width:32px;padding:0}#orientation{right:15px;top:15px;width:104px;height:30px;padding:0 7px;font-size:12px;cursor:pointer}
    #axes{position:absolute;bottom:14px;left:17px;width:76px;height:76px;pointer-events:none}
    #hint{top:15px;left:15px;max-width:calc(100% - 150px);padding:9px 13px;font-size:12px}
    #hint strong{display:block;color:var(--blue);margin-bottom:3px}
    #toast{position:absolute;bottom:79px;left:50%;transform:translateX(-50%);padding:9px 14px;border-radius:7px;background:#23334bee;color:white;max-width:92%;text-align:center;pointer-events:none}
    footer{gap:14px;flex:none;height:32px;background:var(--base);border-top:1px solid var(--line);color:var(--dim);font-size:11px;padding:0 15px;white-space:nowrap}
    footer input{width:13px;height:13px;accent-color:var(--solid-blue)}footer label{display:flex;align-items:center;gap:4px}
    footer #coord{font-variant-numeric:tabular-nums}footer #status{overflow:hidden;text-overflow:ellipsis}
    dialog{padding:22px;border:1px solid var(--line);border-radius:var(--material-radius,12px);width:min(420px,90%);color:var(--ink);box-shadow:0 8px 36px var(--shadow);background:var(--panel)}
    dialog::backdrop{background:#101d344f}dialog p{margin:12px 0 18px;white-space:pre-line}dialog .row{justify-content:flex-end;flex-wrap:wrap}
    #treeToggle,#propsToggle,.dismiss{display:none}
    @container (max-width:1150px){#saved{display:none}header{gap:2px}nav button{padding:0 7px}}
    @container (max-width:990px){
      #treeToggle,#tree .dismiss{display:inline-flex}
      #tree{display:none;position:absolute;top:0;bottom:0;left:0;width:225px;box-shadow:4px 0 14px #2a3a5314}
      #tree.open{display:flex}nav button{padding:0 6px;gap:4px}
      header .minor{display:none}.brand{font-size:14px}.brand img{width:22px;height:22px}header{padding:0 8px}header .sep{margin:0 4px}
    }
    @container (max-width:790px){
      #propsToggle,#inspector .dismiss{display:inline-flex}#inspector{display:none;position:absolute;top:0;bottom:0;right:0;width:232px;box-shadow:-4px 0 14px #2a3a5314}
      #inspector.open{display:flex}nav .optional,#coord,#axes,.brand span{display:none}nav{padding:0 6px}nav button{padding:0 6px}
      header button{gap:4px;padding:0 6px}header #onshape{padding:0 7px}
    }
    @container (max-width:610px){.shape span,header #export span,header .brand,header .sep,#scaleText,#hint .sub{display:none}#project{width:90px}footer{gap:6px}#orientation{width:84px}#hint{max-width:calc(100% - 123px)}}
    @media (max-height:660px){header{height:43px}nav{height:40px}footer{height:26px}.block{padding:10px 13px;gap:7px}.feature{height:32px}aside .section{padding:8px 12px;min-height:37px}.dock{bottom:10px}}
  </style>
  <div id="studio">
    <header>
      <div class="brand"><img id="cadLogo" alt="" draggable="false" hidden><span>Velocity CAD</span></div>
      <span class="sep"></span>
      <input id="project" aria-label="Project name" title="Rename project" maxlength="64"><span id="saved"></span><span class="flex"></span>
      <input type="file" id="pickFile" accept=".vcad,.json" hidden>
    </header>
    <nav aria-label="Modelling tools"></nav>
    <main>
      <aside id="tree">
        <div class="section"><h2 class="flex">Features</h2><span class="count" id="count"></span></div>
        <div id="features"></div><div class="foot">${icon('cube')}<span class="flex">Part studio</span><span class="small">mm</span></div>
      </aside>
      <div id="stage">
        <canvas aria-label="3D part. Drag to orbit, Shift and drag to pan, scroll to zoom." tabindex="0"></canvas>
        <div id="hint" hidden></div>
        <select id="orientation" aria-label="View orientation">
          <option value="free" disabled>Custom</option><option value="iso" selected>Isometric</option>
          <option value="top">Top</option><option value="front">Front</option><option value="right">Right</option>
          <option value="back">Back</option><option value="left">Left</option><option value="bottom">Bottom</option>
        </select>
        <svg id="axes" viewBox="-38 -38 76 76" aria-hidden="true"></svg>
        <div class="dock" aria-label="View controls"></div>
        <div role="status" id="toast" hidden></div>
      </div>
      <aside id="inspector"></aside>
    </main>
    <footer><span class="flex" id="status"></span><span id="coord"></span><span id="scaleText"></span><label><input type="checkbox" id="snap" checked>Snap 1 mm</label><label title="Reverse vertical camera orbit"><input type="checkbox" id="invertY" aria-label="Invert vertical camera orbit">Invert Y</label><b>mm</b></footer>
    <dialog id="dialog"><h2></h2><p></p><div class="row"></div></dialog>
  </div>`;
  if(typeof logoSource==='string' && logoSource.startsWith('data:image/png;base64,')) {
    $('cadLogo').src=logoSource;$('cadLogo').hidden=false;
  }
  const K=velocitySolid(), key='velocity.cad.project.v1',themeKey='velocity.cad.theme.v1',invertKey='velocity.cad.invert-y.v1';
  const canvas=root.querySelector('canvas'), header=root.querySelector('header'), nav=root.querySelector('nav');
  const tree=$('tree'), inspector=$('inspector'), dock=root.querySelector('.dock');
  const labels={rect:'Rectangle',circle:'Circle',hex:'Hexagon',slot:'Slot'};
  const state={project:K.example(),grid:true,selected:-1,sketch:null,mesh:null,theme:'light',invertY:false};
  try {if(localStorage.getItem(themeKey)==='dark')state.theme='dark';} catch {}
  try {state.invertY=localStorage.getItem(invertKey)==='true';} catch {}
  $('invertY').checked=state.invertY;
  $('invertY').onchange=()=>{
    state.invertY=$('invertY').checked;
    try {localStorage.setItem(invertKey,String(state.invertY));} catch {}
  };
  const undo=[],redo=[];
  let tool='select',op='add',pointer=null,toastTimer,restoreWarning='',pending=null;
  let fileRequest=null,fileSequence=0;
  const imported=()=>state.project.format==='velocity-cad-mesh-1';
  const snap=n=>Math.round(n*($('snap').checked?1:100))/($('snap').checked?1:100);
  const fmt=n=>Number(n.toFixed(2)).toLocaleString('en-GB',{maximumFractionDigits:2});
  const node=(tag,cls='',text='')=>{
    const el=document.createElement(tag);el.className=cls;el.textContent=text;return el;
  };
  function button(parent,id,label,ic,action,cls='',title=label) {
    const b=node('button',cls);b.type='button';
    if(id) b.id=id;
    b.title=title;b.setAttribute('aria-label',title);
    if(ic) b.innerHTML=icon(ic);
    if(label) b.append(node('span','',label));
    b.onclick=action;parent.append(b);return b;
  }
  const sep=parent=>parent.append(node('span','sep'));
  function toast(message) {
    $('toast').textContent=message;$('toast').hidden=false;
    clearTimeout(toastTimer);toastTimer=setTimeout(()=>$('toast').hidden=true,3500);
  }
  function dialog(title,message,choices) {
    const d=$('dialog');d.querySelector('h2').textContent=title;d.querySelector('p').textContent=message;
    const row=d.querySelector('.row');row.replaceChildren();
    for(const [label,fn,cls] of choices) button(row,'',label,'',()=>{d.close();fn?.();},cls);
    d.showModal();
  }
  function help(){
    dialog('Working in Velocity CAD',
      'Choose a sketch shape, then drag on the top grid. Circles and hexagons start at the centre. Set the dimensions, base Z and height, then press Extrude or Cut.\n\nSelect a surface or feature to edit it. Features run from top to bottom. Cuts only remove material from earlier features.\n\nDrag to orbit, Shift + drag or middle-drag to pan, scroll to zoom. Use Invert Y in the bottom bar to reverse vertical orbit. F fits the part. Esc cancels. Ctrl + Z undoes an edit.\n\nOne project is kept locally. Save a .vcad file before starting another. Open OBJ, STL, PLY or OFF to view a mesh, inspect dimensions and export it again. Mesh coordinates are treated as millimetres; source sketch history is not available. Fusion F3D files require export to OBJ or STL in Fusion. Onshape opens separately and receives no model data.', [['Got it',null,'primary']]);
  }
  function restore() {
    try {
      const raw=localStorage.getItem(key);
      if(raw) {
        const project=K.read(JSON.parse(raw));
        state.mesh=K.projectMesh(project);state.project=project;
      }
    } catch {restoreWarning='Could not restore the local project. Save a copy to keep your work.';}
    if(!state.mesh)state.mesh=K.projectMesh(state.project);
  }
  function saveLocal() {
    try {
      localStorage.setItem(key,JSON.stringify(state.project));
      $('saved').innerHTML=icon('check')+'Saved locally';
    } catch {$('saved').textContent='Use Save to keep changes';}
  }
  function updateFileButtons() {
    const busy=!!fileRequest;
    $('export').disabled=!state.mesh.tris.length||!!pending||busy;
    $('save').disabled=!!pending||busy;
    for(const id of ['open','new','example'])$(id).disabled=busy;
  }
  function requestFile(cmd,fields,afterSave) {
    if(fileRequest)return;
    const id=++fileSequence;
    fileRequest={id,cmd,afterSave};updateFileButtons();
    try {fileBridge(cmd,{request:id,...fields});}
    catch(e){fileRequest=null;updateFileButtons();toast(e.message||'Could not open the file dialog.');}
  }
  function encodeStl(buffer) {
    const bytes=new Uint8Array(buffer);let output='';
    // Encode whole triples per chunk, so padding is only at the end.
    for(let i=0;i<bytes.length;i+=0x6000)output+=btoa(String.fromCharCode(...bytes.subarray(i,i+0x6000)));
    return output;
  }
  function download(stl=false,afterSave=null) {
    if(fileRequest)return;
    if(pending!==null){toast('Finish the sketch or cancel it first.');return;}
    try {
      const name=state.project.name.replace(/[^a-z0-9 _-]/gi,'_').slice(0,60)||'Velocity';
      const data=stl?K.stl(state.mesh):JSON.stringify(state.project,null,imported()?0:2);
      if(typeof fileBridge==='function'){
        requestFile('cad_write',{kind:stl?'stl':'project',name,payload:stl?encodeStl(data):data},afterSave);
        return;
      }
      const url=URL.createObjectURL(new Blob([data],{type:stl?'model/stl':'application/json'}));
      const a=node('a');a.download=name+(stl?'.stl':'.vcad');a.href=url;
      root.append(a);a.click();a.remove();setTimeout(()=>URL.revokeObjectURL(url),60000);
    } catch(e){toast(e.message);}
  }
  function openProject() {
    if(fileRequest)return;
    if(typeof fileBridge==='function')requestFile('cad_open',{});
    else $('pickFile').click();
  }
  function replaceProject(project) {
    const replace=()=>{if(change(project,-1))setView('iso');};
    const save=typeof fileBridge==='function'?['Save & replace',()=>download(false,replace)]:['Save current',()=>download()];
    dialog('Replace current project?', project.format==='velocity-cad-mesh-1'?'Open '+project.name+' as a 3D mesh? You can inspect, recolour, save and export it. The original sketch history and materials are not imported. Save your current project first if you want to keep it.':'Save a copy first if you want to keep the current project. The new project will become your local draft.',
      [['Cancel'],save,['Replace',replace,'primary']]);
  }
  host.velocityFileResult=(id,result)=>{
    if(!fileRequest||fileRequest.id!==id)return;
    const request=fileRequest;
    fileRequest=null;updateFileButtons();
    switch(result?.status){
      case 'saved':
        toast((result.kind==='stl'?'STL exported: ':'Project saved: ')+result.name);
        request.afterSave?.();break;
      case 'opened':
        try{const project=K.read(result.project);K.projectMesh(project);replaceProject(project);}catch(e){toast(e.message);}
        break;
      case 'cancelled':
        toast(request.cmd==='cad_open'?'Open cancelled.':'Save cancelled. Your project is unchanged.');break;
      default:
        if(result?.message?.startsWith('Fusion archive conversion required.'))dialog('Fusion archive requires conversion',result.message,[['OK',null,'primary']]);
        else toast(result?.message||'File operation failed.');
    }
  };
  $('pickFile').onchange=async e=>{
    const file=e.target.files[0];e.target.value='';if(!file)return;
    try {
      if(file.size>8002200)throw Error('Project exceeds the supported size.');
      replaceProject(K.read(JSON.parse(await file.text())));
    } catch(err){toast(err instanceof SyntaxError?'This file is not a Velocity CAD project.':err.message);}
  };
  restore();
  const viewport=velocityViewport(canvas,K,state,({step,u,v,w})=>{
    $('scaleText').textContent=state.grid?'Grid '+fmt(step)+' mm':'Grid off';
    const axes=['X','Y','Z'].map((name,i)=>({name,x:u[i],y:-v[i],z:w[i],color:(state.theme==='dark'?['#ff8293','#6bdec0','#90bbff']:['#d04a5c','#178569','#266ad6'])[i]}));
    $('axes').innerHTML=axes.sort((a,b)=>a.z-b.z).map(a=>{
      if(Math.abs(a.z)>.99)return '';
      return '<g stroke="'+a.color+'"><path stroke-width="2" d="M0 0L'+a.x*24+' '+a.y*24+'"/><circle cx="'+a.x*24+'" cy="'+a.y*24+'" r="2" fill="'+a.color+'"/><text x="'+a.x*33+'" y="'+(a.y*33+3)+'" text-anchor="middle" font-size="10" font-weight="bold" stroke="none" fill="'+a.color+'">'+a.name+'</text></g>';
    }).join('')+'<circle r="3.5" fill="#526378" stroke="white"/>';
  });
  function applyTheme(save=false) {
    const dark=state.theme==='dark',toggle=$('theme');
    $('studio').dataset.theme=state.theme;
    toggle.innerHTML=icon(dark?'sun':'moon');
    toggle.title=dark?'Switch to light mode':'Switch to dark mode';
    toggle.setAttribute('aria-label',toggle.title);
    toggle.setAttribute('aria-pressed',String(dark));
    if(save)try {localStorage.setItem(themeKey,state.theme);} catch {}
    viewport.request();
  }
  function setView(name) {
    if(tool!=='select'&&name!=='fit'&&name!=='top') resetTool();
    if(name!=='fit')$('orientation').value=name;
    viewport.view(name);refresh();
  }
  function resetTool() {
    tool='select';state.sketch=null;pending=null;pointer=null;
    canvas.classList.remove('drawing');
  }
  function change(next,selected=state.selected,history=true,keepFields=false) {
    try {
      const project=K.read(next), mesh=K.projectMesh(project);
      if(history) {
        undo.push(state.project);if(undo.length>60)undo.shift();
        while(undo.length>1&&undo.reduce((n,p)=>n+(p.mesh?.data.length||0),0)>32000000)undo.shift();
        redo.length=0;
      }
      state.project=project;state.mesh=mesh;state.selected=selected;
      resetTool();refresh(keepFields);saveLocal();
      return true;
    } catch(err){toast(err.message);refresh();return false;}
  }
  function history(from,to) {
    if(pending){cancel();return;}
    if(!from.length)return;
    const prev=state.project;
    if(change(from.at(-1),-1,false)){from.pop();to.push(prev);refresh();viewport.view('fit');}
  }
  function edit(index,patch,keepFields=false) {
    const f=state.project.features.slice();
    f[index]={...f[index],...patch};
    if(f[index].kind==='rect' && ('w' in patch||'d' in patch))
      f[index].radius=Math.min(f[index].radius,Math.floor(Math.min(f[index].w,f[index].d)*50)/100);
    change({...state.project,features:f},index,true,keepFields);
  }
  function remove() {
    if(state.selected<0)return;
    const f=state.project.features.slice();f.splice(state.selected,1);
    change({...state.project,features:f},-1);
  }
  function moveFeature(delta) {
    const f=state.project.features.slice(),i=state.selected,j=i+delta;
    if(j<0||j>=f.length)return;
    [f[i],f[j]]=[f[j],f[i]];change({...state.project,features:f},j);
  }
  function duplicate() {
    const copy={...state.project.features[state.selected]};
    copy.name=copy.name.slice(0,58)+' copy';copy.x+=10;copy.y+=10;copy.hidden=false;
    change({...state.project,features:[...state.project.features,copy]},state.project.features.length);
  }
  function select(id,show=true) {
    if(imported())id=-1;
    resetTool();op='add';state.selected=id;
    if(show && id>=0){inspector.classList.add('open');tree.classList.remove('open');}
    if(id<0)inspector.classList.remove('open');
    refresh();canvas.focus({preventScroll:true});
  }
  function cancel() {
    const wasDrawing=tool!=='select';op='add';
    resetTool();select(-1);if(wasDrawing)setView('iso');
  }
  function start(kind) {
    if(imported()){toast('Imported meshes do not have editable sketch features.');return;}
    if(state.project.features.length>=K.limit){toast('A part can have up to 32 features.');return;}
    if(!state.project.features.some(f=>!f.hidden&&f.op==='add'))op='add';
    resetTool();tool=kind;state.selected=-1;
    canvas.classList.add('drawing');tree.classList.remove('open');inspector.classList.remove('open');
    setView('top');canvas.focus({preventScroll:true});
  }
  function setOp(next,editCurrent=false) {
    if(imported())return;
    op=next;
    if(pending){
      if(pending.op!==op && op==='cut') {
        pending.z=state.mesh.min[2];
        pending.h=Math.min(1000,Math.max(10,state.mesh.max[2]-pending.z));
      }
      pending.op=op;state.sketch=pending;refresh();return;
    }
    if(editCurrent&&tool==='select'&&state.selected>=0){edit(state.selected,{op});op='add';return;}
    if(tool==='select')start(next==='cut'?'circle':'rect');
    else refresh();
  }
  function finish() {
    if(!pending)return;
    const previousVolume=state.mesh.volume;
    const project={...state.project,features:[...state.project.features,pending]};
    if(change(project,project.features.length-1)) {
      if(op==='cut' && Math.abs(state.mesh.volume-previousVolume)<1e-6)
        toast('The cut missed the part. Adjust its position or height.');
      op='add';setView('iso');
      $('features').lastElementChild?.scrollIntoView({block:'nearest'});
    }
  }
  $('project').onchange=e=>change({...state.project,name:e.target.value});
  button(header,'new','New','new',()=>replaceProject({format:'velocity-cad-1',name:'Untitled part',features:[]}));
  button(header,'open','Open','open',openProject);
  button(header,'save','Save','save',()=>download(),'','Save project (Ctrl+S)');
  for(const id of ['new','open','save']) $(id).querySelector('span').className='minor';
  button(header,'export','Export STL','out',()=>download(true));
  button(header,'theme','','moon',()=>{state.theme=state.theme==='dark'?'light':'dark';applyTheme(true);},'','Switch theme');
  applyTheme();
  button(header,'onshape','Open Onshape','external',openOnshape);
  button(nav,'treeToggle','','tree',()=>{tree.classList.toggle('open');inspector.classList.remove('open');},'','Features');
  button(nav,'undo','','undo',()=>history(undo,redo),'','Undo (Ctrl+Z)');
  button(nav,'redo','','redo',()=>history(redo,undo),'','Redo (Ctrl+Y)');
  sep(nav);
  button(nav,'select','Sketch','select',cancel,'','Sketch: select or orbit (Esc)');
  for(const k of K.kinds)button(nav,k,labels[k],k,()=>start(k),'shape');
  sep(nav);
  button(nav,'add','Extrude','add',()=>pending&&op==='add'?finish():setOp('add'));
  button(nav,'cut','Cut','cut',()=>pending&&op==='cut'?finish():setOp('cut'));
  nav.append(node('span','flex'));
  button(nav,'example','Example','cube',()=>replaceProject(K.example()),'optional','Load example part');
  button(nav,'help','','help',help,'','Help and shortcuts');
  button(nav,'propsToggle','','settings',()=>{inspector.classList.toggle('open');tree.classList.remove('open');},'','Properties');
  button(tree.querySelector('.section'),'','','close',()=>tree.classList.remove('open'),'dismiss','Hide features');
  button(dock,'minus','','minus',()=>viewport.zoom(0.8),'','Zoom out');
  button(dock,'plus','','new',()=>viewport.zoom(1.25),'','Zoom in');
  button(dock,'fit','','fit',()=>setView('fit'),'','Fit part (F)');
  sep(dock);
  button(dock,'iso','','cube',()=>setView('iso'),'','Isometric view');
  button(dock,'grid','','grid',()=>{state.grid=!state.grid;refresh();},'','Toggle grid');
  $('orientation').onchange=e=>setView(e.target.value);
  function features() {
    const list=$('features'),scroll=list.scrollTop;
    list.replaceChildren();$('count').textContent=imported()?1:state.project.features.length;
    if(imported()){
      const b=node('div','block');
      b.append(node('h3','','Imported mesh'),node('p','',state.project.mesh.source.toUpperCase()+' · '+state.mesh.tris.length.toLocaleString('en-GB')+' triangles'),node('p','','Mesh geometry only; no sketch features.'));
      list.append(b);return;
    }
    if(!state.project.features.length) {
      const b=node('div','block');b.append(node('h3','','Start a sketch'),node('p','','Choose a shape above and drag on the grid.'));
      button(b,'','Load example','cube',()=>replaceProject(K.example()),'outlined');
      list.append(b);
    }
    state.project.features.forEach((f,i)=>{
      const row=node('div','feature '+f.op+(f.hidden?' off':'')+(state.selected===i?' on':''));
      button(row,'',f.name,f.kind,()=>select(i),'',f.name+' · '+(f.op==='add'?'Extrude':'Cut')+' '+f.h+' mm');
      button(row,'','',f.hidden?'hidden':'eye',()=>edit(i,{hidden:!f.hidden}),'',(f.hidden?'Enable ':'Suppress ')+f.name);
      list.append(row);
    });
    list.scrollTop=scroll;
  }
  function properties() {
    const old=inspector.scrollTop, f=pending||state.project.features[state.selected], idx=state.selected;
    const caption=imported()?'Mesh properties':f?(pending?'New extrusion':'Edit feature'):tool==='select'?'Part properties':'Sketch';
    const same=inspector.dataset.key===caption+idx;inspector.dataset.key=caption+idx;
    const head=node('div','section');head.append(node('h2','flex',caption));
    button(head,'','','close',()=>{if(pending) cancel();else if(f)select(-1);inspector.classList.remove('open');},f?'':'dismiss','Close properties');
    inspector.replaceChildren(head);
    function block(label) {
      const box=node('div','block');if(label)box.append(node('h3','',label));inspector.append(box);return box;
    }
    function line(box,name,value) {
      const row=node('div','row');row.append(node('span','muted',name),node('span','value',value));box.append(row);
    }
    if(!f) {
      if(tool!=='select') {
        const b=block(labels[tool]+' on the XY plane');
        b.append(node('p','','Drag to draw. Enter the exact size after you release the mouse.'));
        button(b,'','Cancel sketch','close',cancel,'outlined');return;
      }
      const dims=block('Dimensions');
      const sizes=state.mesh.max.map((v,i)=>v-state.mesh.min[i]);
      for(const [i,name] of ['Width · X','Depth · Y','Height · Z'].entries())
        line(dims,name,fmt(state.mesh.tris.length?sizes[i]:0)+' mm');
      if(imported()){
        line(dims,'Triangles',state.mesh.tris.length.toLocaleString('en-GB'));
        line(dims,'Format',state.project.mesh.source.toUpperCase());
        const b=block('Appearance');
        swatches(b,state.project.mesh.color,color=>change({...state.project,mesh:{...state.project.mesh,color}}));
        const note=block('Imported model');
        note.append(node('p','','Coordinates are interpreted as millimetres. Source materials and parametric features are not imported.'));
        return;
      }
      line(dims,'Volume',fmt(state.mesh.volume/1000)+' cm³');
      const b=block('Appearance');
      swatches(b,null,color=>change({...state.project,features:state.project.features.map(t=>({...t,color}))}));
      b.querySelectorAll('button').forEach((el,i)=>el.classList.toggle('on',state.project.features.some(t=>t.op==='add')&&state.project.features.every(t=>t.op==='cut'||t.color===K.palette[i])));
      const guide=block('Quick start');
      guide.append(node('p','','Select a feature to edit its dimensions, or draw a new sketch on the grid.'));
      button(guide,'','Create sketch','rect',()=>start('rect'),'primary wide');
      button(guide,'','Controls & shortcuts','help',help,'outlined wide');
      return;
    }
    function swatches(box,selected,fn) {
      const sw=node('div','swatches');
      K.palette.forEach((color,i)=>{
        const b=button(sw,'','','',()=>fn(color),selected===color?'on':'',['Blue','Steel','Teal','Orange','Violet','Rose'][i]);
        b.style.backgroundColor=color;
      });box.append(sw);
    }
    function update(patch,keepFields=false) {
      if(!pending) return edit(idx,patch,keepFields);
      try {
        const next={...pending,...patch};
        if('w' in patch||'d' in patch)next.radius=Math.min(next.radius,Math.floor(Math.min(next.w,next.d)*50)/100);
        pending=K.read({...state.project,features:[next]}).features[0];
        state.sketch=pending;
      }catch(err){toast(err.message);}
      refresh(keepFields);
    }
    function field(box,name,key) {
      const row=node('label','field',name), input=node('input');
      input.type='number';input.value=f[key];input.step='any';input.setAttribute('aria-label',name);
      input.dataset.field=key;input.onchange=()=>update({[key]:input.valueAsNumber},true);row.append(input);box.append(row);
    }
    const info=block(''),name=node('input');name.value=f.name;name.maxLength=64;name.setAttribute('aria-label','Feature name');
    name.dataset.field="name";name.onchange=()=>update({name:name.value},true);info.append(name);
    const group=node('div','group');
    for(const [k,label] of [['add','Extrude'],['cut','Cut']])
      button(group,'',label,k,()=>setOp(k,true),k+(k===f.op?' on':''));
    info.append(group);
    if(pending) {
      const actions=node('div','row');
      button(actions,'cancelSketch','Cancel','',cancel,'outlined flex');
      button(actions,'finish',op==='add'?'Extrude':'Cut','check',finish,'primary flex');info.append(actions);
    }
    const size=block(labels[f.kind]+' · mm');
    field(size,f.kind==='circle'?'Diameter':f.kind==='hex'?'Across corners':'Width','w');
    if(['rect','slot'].includes(f.kind))field(size,'Depth','d');
    if(f.kind==='rect')field(size,'Corner radius','radius');
    field(size,'Height','h');
    const pos=block('Position · mm');
    field(pos,'Centre X','x');field(pos,'Centre Y','y');field(pos,'Base Z','z');
    if(f.kind!=='circle')field(pos,'Angle (°)','angle');
    if(f.op==='add')swatches(block('Colour'),f.color,color=>update({color}));
    if(!pending) {
      const actions=block('Feature order'),row=node('div','row');
      button(row,'','','up',()=>moveFeature(-1),'outlined','Move earlier').disabled=idx===0;
      button(row,'','','down',()=>moveFeature(1),'outlined','Move later').disabled=idx===state.project.features.length-1;
      button(row,'','','copy',duplicate,'outlined','Duplicate feature');
      button(row,'','','remove',remove,'outlined danger','Delete feature');
      actions.append(row);button(actions,'done','Done','check',()=>select(-1),'primary');
    }
    inspector.scrollTop=same?old:0;
  }
  function refresh(keepFields=false) {
    $('project').value=state.project.name;
    $('project').disabled=tool!=='select';
    $('undo').disabled=!undo.length&&!pending;$('redo').disabled=!redo.length||!!pending;
    updateFileButtons();
    $('cut').disabled=imported()||!state.mesh.tris.length;
    $('add').disabled=imported();
    for(const k of K.kinds)$(k).disabled=imported();
    for(const k of ['select',...K.kinds])$(k).classList.toggle('on',k===tool);
    const action=tool!=='select'?op:null;
    for(const k of ['add','cut'])$(k).classList.toggle('on',k===action);
    $('grid').classList.toggle('on',state.grid);
    const hint=$('hint');hint.hidden=tool==='select';hint.replaceChildren();
    if(!hint.hidden) {
      const radial=['circle','hex'].includes(tool);
      hint.append(node('strong','',labels[tool]+' · Top plane'),node('span','sub',pending?'Adjust the dimensions, then press Enter.':radial?'Drag from the centre to set the radius.':'Drag between two opposite corners.'));
    }
    $('status').textContent=imported()?'Imported mesh · Drag to orbit · Scroll to zoom':tool==='select'?'Drag to orbit   ·   Shift + drag to pan   ·   Scroll to zoom':'Sketch on XY   ·   Esc to cancel';
    features();
    // A change event can be fired while clicking the next field or the
    // confirmation button. Preserve its DOM node until the click completes.
    const edited=pending||state.project.features[state.selected];
    if(keepFields&&edited) {
      for(const input of inspector.querySelectorAll('input'))input.value=edited[input.dataset.field];
    } else properties();
    viewport.request();
  }
  const point=e=>{const r=canvas.getBoundingClientRect();return [e.clientX-r.left,e.clientY-r.top];};
  const world=p=>viewport.unproject(...p)?.map(snap);
  function drawSketch(p,q) {
    const [x,y]=p,a=q[0]-x,b=q[1]-y;
    const radial=tool==='circle'||tool==='hex',size=Math.round(200*Math.hypot(a,b))/100;
    const w=radial?size:Math.round(Math.abs(a)*100)/100,d=radial?size:Math.round(Math.abs(b)*100)/100;
    const z=op==='cut'?state.mesh.min[2]:0;
    const height=op==='cut'?Math.min(1000,Math.max(10,state.mesh.max[2]-z)):12;
    return {kind:tool,name:(op==='cut'?'Cut ':labels[tool]+' ')+(state.project.features.length+1),
      op,x:radial?x:x+a/2,y:radial?y:y+b/2,w,d,z,h:height,angle:0,radius:0,color:K.palette[0]};
  }
  canvas.oncontextmenu=e=>e.preventDefault();
  canvas.onwheel=e=>{e.preventDefault();viewport.zoom(Math.exp(-Math.sign(e.deltaY)*0.14),...point(e));};
  canvas.onpointerdown=e=>{
    if(pointer)return;
    canvas.focus({preventScroll:true});canvas.setPointerCapture(e.pointerId);
    const p=point(e),pan=e.shiftKey||e.button===1||e.button===2;
    pointer={id:e.pointerId,p,start:p,from:world(p),mode:pan?'pan':tool==='select'?'orbit':'draw',moved:false};
  };
  canvas.onpointermove=e=>{
    const p=point(e), q=world(p);
    $('coord').textContent=q?'X '+fmt(q[0])+'    Y '+fmt(q[1]):'';
    if(!pointer||pointer.id!==e.pointerId)return;
    const a=p[0]-pointer.p[0],b=p[1]-pointer.p[1];
    if(!pointer.moved && Math.hypot(p[0]-pointer.start[0],p[1]-pointer.start[1])<3)return;
    pointer.moved=true;pointer.p=p;
    if(pointer.mode==='pan')viewport.pan(a,b);
    else if(pointer.mode==='orbit'){$('orientation').value='free';viewport.orbit(a,b);}
    else if(q && pointer.from){state.sketch=drawSketch(pointer.from,q);viewport.request(true);}
  };
  canvas.onpointerup=e=>{
    if(!pointer||pointer.id!==e.pointerId)return;
    const drag=pointer;pointer=null;
    if(drag.mode==='orbit'&&!drag.moved)select(viewport.pick(...point(e)));
    if(drag.mode==='draw') {
      try {
        if(!drag.moved||!state.sketch?.w||!state.sketch.d)throw Error('Drag on the grid to draw a shape.');
        pending=K.read({...state.project,features:[state.sketch]}).features[0];inspector.classList.add('open');
      }catch(err){toast(err.message);}
      state.sketch=pending;refresh();
    }
  };
  canvas.onlostpointercapture=()=>{if(pointer){pointer=null;state.sketch=pending;viewport.request();}};
  canvas.onpointerleave=()=>{$('coord').textContent='';};
  root.addEventListener('keydown',e=>{
    if($('dialog').open)return;
    const k=e.key.toLowerCase(),ctrl=e.ctrlKey||e.metaKey;
    if(e.target.matches('input,select')) {
      if(k==='enter'&&e.target.matches('input')){e.preventDefault();e.target.blur();canvas.focus();}
      if(!(ctrl&&k==='s'))return;
      e.target.blur();
    }
    if(ctrl&&k==='s')download();
    else if(ctrl&&k==='z'&&!e.shiftKey)history(undo,redo);
    else if(ctrl&&(k==='y'||(k==='z'&&e.shiftKey)))history(redo,undo);
    else if(k==='escape')cancel();
    else if(k==='delete')remove();
    else if(k==='enter'&&pending&&e.target===canvas)finish();
    else if(!ctrl&&!e.altKey&&k==='f')setView('fit');
    else return;
    e.preventDefault();e.stopPropagation();
  });
  refresh();
  if(restoreWarning) toast(restoreWarning);else saveLocal();
  return host;
}

