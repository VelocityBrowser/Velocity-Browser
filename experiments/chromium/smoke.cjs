// Only packaged on the test runner. Uses two loopback fixtures and no third-party websites.
const {app,BrowserWindow,webContents}=require('electron')
const assert=require('node:assert/strict')
const http=require('node:http'),fs=require('node:fs')
const pause=ms=>new Promise(resolve=>setTimeout(resolve,ms))
const server=http.createServer((_req,res)=>{
  res.setHeader('Content-Type','text/html')
  res.end('<!doctype html><title>Local fixture</title><p>Velocity test</p>')
})
const report=process.env.VELOCITY_LAB_REPORT
function end(code,message){
  fs.writeFileSync(report,message)
  server.close()
  app.exit(code)
}
async function waitFor(check,label){
  for(let n=0;n<100;n++){
    if(await check())return
    await pause(100)
  }
  throw Error('Timed out at '+label)
}
require('./app/main.cjs')
app.whenReady().then(async()=>{
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
  const local='http://127.0.0.1:'+server.address().port+'/'
  const wc=BrowserWindow.getAllWindows()[0].webContents
  const evaluate=s=>wc.executeJavaScript(s)
  await waitFor(()=>evaluate("document.querySelectorAll('.tab.active').length===1"),'shell')
  assert.equal(await evaluate("document.querySelectorAll('#theme option').length"),14)
  assert.equal(await evaluate("document.querySelector('.toolbar').getBoundingClientRect().bottom"),91)
  assert.equal(await evaluate("typeof require"),'undefined')
  assert.equal(webContents.getAllWebContents().length,1)
  await evaluate("document.getElementById('new').click()")
  await waitFor(()=>evaluate("document.querySelectorAll('.tab').length===2"),'new tab')
  assert.equal(webContents.getAllWebContents().length,1)
  await evaluate('window.velocity.send("navigate",'+JSON.stringify(local)+')')
  await waitFor(()=>evaluate("document.querySelector('.tab.active .tabname')?.textContent==='Local fixture'"),'local page')
  const guest=webContents.getAllWebContents().find(c=>c!==wc)
  assert(guest && guest.getURL()===local)
  assert.equal(await guest.executeJavaScript('typeof window.velocity+":"+typeof require+":"+typeof process'),'undefined:undefined:undefined')
  assert.notEqual(guest.session,wc.session)
  await evaluate("document.querySelector('.tab').click()")
  await waitFor(()=>evaluate("!document.querySelector('#start').hidden"),'return home')
  await evaluate("document.querySelectorAll('.tab')[1].click()")
  await waitFor(()=>evaluate("document.querySelector('#start').hidden"),'switch back')
  await evaluate("document.querySelector('.tab.active .close').click()")
  await waitFor(()=>guest.isDestroyed(),'close renderer')
  end(0,'Passed shell, 14 themes, layout, lazy creation, loopback, session and bridge isolation, switch and close.')
}).catch(err=>end(1,err.stack))
