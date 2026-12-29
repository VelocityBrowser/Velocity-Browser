// Only the local shell receives a bridge. No Node or IPC in website views.
const {contextBridge,ipcRenderer}=require('electron')
contextBridge.exposeInMainWorld('velocity',{
  send:(action,value)=>ipcRenderer.send('velocity:command',action,value),
  receive:callback=>ipcRenderer.on('velocity:state',(_event,state)=>callback(state))
})
