'use strict'
const {app,BrowserWindow,WebContentsView,ipcMain,session,Menu}=require('electron')
const path=require('node:path'), fs=require('node:fs')
const {pathToFileURL}=require('node:url')
const {httpUrl,address,blockRequest,canPark,videoSite}=require('./policy.cjs')
const base=path.join(app.getPath('appData'),'VelocityChromiumLab')
fs.mkdirSync(base,{recursive:true})
app.setPath('userData',base)
app.setPath('sessionData',base)
app.enableSandbox()
const shell=pathToFileURL(path.join(__dirname,'index.html')).href
const safe={sandbox:true,nodeIntegration:false,nodeIntegrationInSubFrames:false,
  webSecurity:true,contextIsolation:true,webviewTag:false,allowRunningInsecureContent:false,
  backgroundThrottling:true,devTools:false,disableDialogs:true}
const tabs=new Map(), byContents=new Map()
const media=fs.readFileSync(path.join(__dirname,'generated/media.js'),'utf8')
let win,pages,active=0,serial=0,blocked=0,saver=false,filter=true,pending=false,ready=false
let stats={ram:null,cpu:null}, timer, measured=0
const here=()=>tabs.get(active)
const live=t=>t?.view?.webContents
function snapshot(){
  const wc=live(here())
  return {active,blocked,saver,filter,stats,engine:process.versions.chrome,
    back:!!wc?.navigationHistory.canGoBack(),forward:!!wc?.navigationHistory.canGoForward(),
    tabs:Array.from(tabs.values(),t=>({id:t.id,title:t.title,url:t.url,busy:t.busy,
      pinned:t.pinned,parked:!!t.url&&!t.view&&!t.error,error:t.error,audio:t.media}))}
}
function paint(){
  if(pending || !ready) return
  pending=true
  setImmediate(()=>{
    pending=false
    if(ready && !win.isDestroyed()) win.webContents.send('velocity:state',snapshot())
  })
}
function layout(){
  const v=here()?.view
  if(!v || win.isDestroyed()) return
  const [width,height]=win.getContentSize()
  v.setBounds({x:0,y:91,width,height:Math.max(0,height-91)})
}
function drop(t){
  const v=t.view
  if(!v) return
  const wc=v.webContents
  byContents.delete(t.contentsId)
  t.view=null
  t.busy=false
  t.media=false
  if(!win.isDestroyed()) win.contentView.removeChildView(v)
  if(!wc.isDestroyed()) wc.close()
}
function add(url=''){
  if(tabs.size>=100) return
  const t={id:++serial,url,title:url||'New tab',busy:false,pinned:false,edited:false,media:false,
    view:null,lastActive:Date.now(),epoch:0,post:false,error:''}
  tabs.set(t.id,t)
  select(t.id)
}
function close(id){
  const t=tabs.get(id)
  if(!t) return
  const list=[...tabs.keys()],i=list.indexOf(id)
  drop(t)
  tabs.delete(id)
  if(!tabs.size) return add()
  if(active===id) select(list[i+1]||list[i-1])
  else paint()
}
function select(id){
  const t=tabs.get(id)
  if(!t) return
  const old=here()
  if(old && old!==t) {
    old.lastActive=Date.now()
    old.view?.setVisible(false)
  }
  active=id
  t.lastActive=Date.now()
  if(t.url && !t.view && !t.error) load(t,t.url)
  if(t.view) {layout();t.view.setVisible(true);live(t).focus()}
  else win.webContents.focus()
  paint()
}
function shortcuts(wc){
  wc.on('before-input-event',(event,k)=>{
    if(k.type!=='keyDown'||k.alt || k.meta) return
    const key=k.key.toLowerCase()
    if(k.control && key==='tab'){
      const ids=[...tabs.keys()]
      event.preventDefault()
      select(ids[(ids.indexOf(active)+(k.shift?-1:1)+ids.length)%ids.length])
    }else if(k.control && !k.shift && ['l','t','w','r'].includes(key)){
      event.preventDefault()
      if(key==='l') {win.webContents.focus();win.webContents.send('velocity:state',{focus:true})}
      if(key==='w') close(active)
      if(key==='t') add()
      if(key==='r') live(here())?.reload()
    }
  })
}
function fail(t,message){
  drop(t)
  t.error=message
  t.title='Page unavailable'
  paint()
}
function attach(t){
  const view=new WebContentsView({webPreferences:{...safe,session:pages}})
  const wc=view.webContents
  t.view=view
  t.contentsId=wc.id
  byContents.set(wc.id,t)
  const current=()=>t.view===view
  wc.setWindowOpenHandler(()=>({action:'deny'}))
  for(const type of ['will-navigate','will-redirect']){
    wc.on(type,(event,url)=>{
      if(event.isMainFrame===false) return
      if(!httpUrl(event.url||url)) event.preventDefault()
    })
  }
  wc.on('context-menu',(_event,params)=>{
    if(current() && t.id===active && httpUrl(params.linkURL))
      Menu.buildFromTemplate([{label:'Open link in new tab',click:()=>add(params.linkURL)}]).popup({window:win})
  })
  wc.on('before-input-event',(_e,k)=>{if(current() && k.type==='keyDown' && !k.control)t.edited=true})
  shortcuts(wc)
  wc.on('did-start-loading',()=>{if(current()){t.busy=true;t.epoch++;paint()}})
  wc.on('did-stop-loading',()=>{if(current()){t.busy=false;paint()}})
  function committed(){
    if(!current()) return
    const url=wc.getURL()
    if(!httpUrl(url))return
    t.url=url
    t.title=wc.getTitle()||url
    t.epoch++
    paint()
  }
  wc.on('did-navigate',committed)
  wc.on('did-navigate-in-page',(_e,_url,main)=>{if(main)committed()})
  wc.on('page-title-updated',(_e,title)=>{if(current()){t.title=title.slice(0,180);paint()}})
  wc.on('audio-state-changed',()=>{if(current()){t.media=wc.isCurrentlyAudible();t.lastActive=Date.now();paint()}})
  wc.on('dom-ready',()=>{
    if(current() && videoSite(wc.getURL()))
      wc.executeJavaScriptInIsolatedWorld(1001,[{code:media}]).catch(()=>{})
  })
  wc.on('render-process-gone',()=>{if(current())fail(t,'This tab stopped responding. Reload to retry.')})
  wc.on('did-fail-load',(_e,code,_msg,_url,main)=>{
    if(main && code!==-3 && current()) fail(t,'Could not load the page (error '+code+').')
  })
  wc.on('destroyed',()=>{if(current()){byContents.delete(t.contentsId);t.view=null;t.busy=false;paint()}})
  win.contentView.addChildView(view)
  layout()
  view.setVisible(t.id===active)
  return wc
}
function load(t,url){
  if(!httpUrl(url))return
  t.error=''
  const wc=live(t)||attach(t)
  t.busy=true
  t.epoch++
  t.url=url
  t.title=url
  const epoch=t.epoch
  wc.loadURL(url).catch(err=>{
    if(live(t)===wc && epoch===t.epoch && err.code!=='ERR_ABORTED')fail(t,'Could not load this address.')
  })
  if(t.id===active)wc.focus()
  paint()
}
// Parking is opt-in. Reload only an untouched, quiet GET document, checking
// tab identity and navigation state again after the asynchronous DOM probe.
const quietPage="document.hidden && document.readyState==='complete' && !document.pictureInPictureElement && !document.fullscreenElement && !document.querySelector('audio,video,iframe,canvas,form,input,textarea,select,[contenteditable],object,embed')"
async function park(t){
  const wc=live(t), epoch=t.epoch
  if(!saver || t.probing || !canPark(t,active,Date.now()) || wc.isCurrentlyAudible()) return
  t.probing=true
  try {
    const ok=await wc.executeJavaScriptInIsolatedWorld(1002,[{code:quietPage}])
    if(ok===true && saver && live(t)===wc && epoch===t.epoch && canPark(t,active,Date.now()) &&
      !wc.isCurrentlyAudible() && !wc.isLoading() && wc.getURL()===t.url) {drop(t);paint()}
  }catch{}finally{t.probing=false}
}
function sample(){
  if(!ready)return
  const now=Date.now()
  if(saver)for(const t of tabs.values()) void park(t)
  if(!here()?.view && now-measured>=4000){
    const metrics=app.getAppMetrics()
    stats={ram:Math.round(metrics.reduce((n,p)=>n+p.memory.workingSetSize,0)/1024),
      cpu:metrics.reduce((n,p)=>n+p.cpu.percentCPUUsage,0).toFixed(1)}
    measured=now
    paint()
  }
}
function configure(s){
  s.setPermissionRequestHandler((_wc,_permission,answer)=>answer(false))
  s.setPermissionCheckHandler(()=>false)
  s.setDevicePermissionHandler(()=>false)
  s.on('will-download',e=>e.preventDefault())
  s.on('select-usb-device',e=>e.preventDefault())
}
function setupPages(){
  pages=session.fromPartition('velocity-lab-pages')
  configure(pages)
  pages.webRequest.onBeforeRequest((req,done)=>{
    const t=byContents.get(req.webContentsId)
    if(req.resourceType==='mainFrame'){
      if(t && req.method!=='GET')t.post=true
      return done({cancel:!httpUrl(req.url)})
    }
    if(filter && blockRequest(req.url,t?.url)) {blocked++;return done({cancel:true})}
    done({})
  })
}
function menu(){
  Menu.buildFromTemplate([
    {label:'Memory saver · unload eligible tabs after 1 minute',type:'checkbox',checked:saver,
      click:item=>{saver=item.checked;paint()}},
    {label:'Block common ad and tracker domains',type:'checkbox',checked:filter,
      click:item=>{filter=item.checked;paint()}},
    {type:'separator'},
    {label:'Open performance overview',click:()=>add()},
    {label:'Chromium '+process.versions.chrome,enabled:false}
  ]).popup({window:win})
}
function command(action,value){
  const t=here(),wc=live(t)
  switch(action){
    case 'navigate':{
      const url=address(value)
      if(url)load(t,url)
      else win.webContents.send('velocity:state',{invalid:true})
      break
    }
    case 'select':select(value);break
    case 'close':close(value);break
    case 'pin':if(tabs.has(value)){const item=tabs.get(value);item.pinned=!item.pinned;paint()}break
    case 'new':case 'home':add();break
    case 'back':if(wc?.navigationHistory.canGoBack())wc.navigationHistory.goBack();break
    case 'forward':if(wc?.navigationHistory.canGoForward())wc.navigationHistory.goForward();break
    case 'reload':if(wc)wc.reload();else if(t.error)load(t,t.url);break
    case 'settings':menu();break
    case 'min':win.minimize();break
    case 'max':if(win.isMaximized())win.unmaximize();else win.maximize();break
    case 'quit':win.close();break
    case 'ready':ready=true;sample();paint();break
  }
}
function start(){
  setupPages()
  const local=session.fromPartition('velocity-lab-shell')
  configure(local)
  win=new BrowserWindow({width:1350,height:850,minWidth:720,minHeight:460,frame:false,
    icon:path.join(__dirname,'generated/velocity.png'),backgroundColor:'#111116',
    webPreferences:{...safe,session:local,preload:path.join(__dirname,'preload.cjs')}})
  Menu.setApplicationMenu(null)
  const wc=win.webContents
  wc.on('will-navigate',e=>e.preventDefault())
  wc.setWindowOpenHandler(()=>({action:'deny'}))
  shortcuts(wc)
  win.on('resize',layout)
  ipcMain.on('velocity:command',(event,action,value)=>{
    if(!win.isDestroyed() && event.sender===wc && event.senderFrame===wc.mainFrame &&
       event.senderFrame.url===shell)command(action,value)
  })
  win.on('close',()=>{ready=false;clearInterval(timer);for(const t of tabs.values())drop(t)})
  add()
  timer=setInterval(sample,5000)
  win.loadURL(shell).catch(err=>{console.error(err);app.exit(1)})
}
app.whenReady().then(start)
app.on('window-all-closed',()=>app.quit())
