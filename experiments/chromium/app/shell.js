'use strict'
const velocityMark='<img class="velocity-mark" src="generated/velocity.png" alt="" draggable="false">'
const clearGlassTabHover=installGlassTabHover($('tabs'),document.documentElement)
const {send,receive}=window.velocity
const field=$('address')
let selected=null,strip='',lastURL=''
$('homeBody').prepend(velocityHero())
for(const id of ['back','forward','reload','home','settings','new','min','max','quit']){
  const b=$(id)
  if(b.classList.contains('tool')) {b.innerHTML=svg(id);b.setAttribute('aria-label',b.title)}
  b.onclick=()=>send(id)
}
$('brand').onclick=()=>send('settings')
$('retry').onclick=()=>send('reload')
$('magnify').innerHTML=svg('search')
$('go').innerHTML=svg('arrow')
for(const [name,label] of frameThemes)$('theme').add(new Option(label,name))
$('theme').onchange=()=>applyFrameAppearance({frame_theme:$('theme').value})
$('theme').onchange()
field.onfocus=()=>field.select()
field.onblur=()=>{field.value=lastURL;field.setCustomValidity('')}
field.oninput=()=>field.setCustomValidity('')
field.onkeydown=e=>{if(e.key==='Escape')field.blur()}
function navigate(node){
  const value=node.value.trim()
  if(!value)return
  node.blur()
  send('navigate',value)
}
$('addressform').onsubmit=e=>{e.preventDefault();navigate(field)}
$('search').onsubmit=e=>{e.preventDefault();navigate($('query'))}
function drawTabs(state){
  const key=JSON.stringify([state.active,state.tabs])
  if(key===strip)return
  strip=key
  clearGlassTabHover()
  const list=$('tabs'),scroll=list.scrollLeft
  const nodes=state.tabs.map(t=>{
    const a=el('div','tab'+(t.id===state.active?' active':''))
    a.setAttribute('role','tab')
    a.setAttribute('aria-selected',String(t.id===state.active))
    a.tabIndex=0
    a.title=t.title+(t.parked?' (unloaded)':'')+' · Right-click to '+(t.pinned?'unpin':'pin')
    a.onclick=()=>send('select',t.id)
    a.onkeydown=e=>{if(e.key==='Enter'&&e.target===a)a.click()}
    a.oncontextmenu=e=>{e.preventDefault();send('pin',t.id)}
    a.onauxclick=e=>{if(e.button===1)send('close',t.id)}
    const mark=el('span','tabmark')
    mark.innerHTML=t.pinned?svg('pin'):t.url?svg('globe'):velocityMark
    if(t.parked)mark.classList.add('sleeping-mark')
    if(t.busy)mark.classList.add('loading-mark')
    const close=btn('',e=>{e.stopPropagation();send('close',t.id)},'close')
    close.innerHTML=svg('close')
    close.setAttribute('aria-label','Close tab')
    a.append(mark,el('span','tabname',t.title),close)
    return a
  })
  list.replaceChildren(...nodes)
  list.scrollLeft=scroll
  if(selected!==state.active)list.querySelector('.active')?.scrollIntoView({block:'nearest',inline:'nearest'})
}
receive(state=>{
  if(state.focus){field.focus();field.select();return}
  if(state.invalid){field.focus();field.setCustomValidity('Enter an HTTP or HTTPS address or a search term.');field.reportValidity();return}
  const t=state.tabs.find(tab=>tab.id===state.active)
  if(!t)return
  drawTabs(state)
  const changed=selected!==state.active
  selected=t.id
  lastURL=t.url
  if(changed || document.activeElement!==field)field.value=t.url
  $('security').textContent=t.url.startsWith('http:')?'Not secure':t.url?'':''
  if(t.url.startsWith('https:'))$('security').innerHTML=svg('globe')
  $('back').disabled=!state.back
  $('forward').disabled=!state.forward
  $('reload').disabled=!t.url
  $('start').hidden=!!t.url
  $('error').hidden=!t.error
  $('reason').textContent=t.error
  if(changed && !t.url){$('query').value='';field.focus()}
  $('ram').textContent=state.stats.ram+' MB working set'
  $('cpu').textContent=state.stats.cpu+'% CPU'
  $('parked').textContent=state.tabs.filter(tab=>tab.parked).length+' unloaded'
  $('blocked').textContent=state.blocked+' blocked'
  $('runtime').textContent='Chromium '+state.engine+' · Memory saver '+(state.saver?'on':'off')+' · Filtering '+(state.filter?'on':'off')
})
send('ready')
