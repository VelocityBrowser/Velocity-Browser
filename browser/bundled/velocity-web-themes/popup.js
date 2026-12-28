(async () => {
  'use strict';
  const {palettes,defaults,settings,hostname}=VelocityTheme;
  const $=id=>document.getElementById(id);
  const status=$('status');
  let host='', value=settings();
  const list=$('paletteList');
  for(const [key,palette] of Object.entries(palettes)) {
    const label=document.createElement('label');label.className='palette';
    const input=document.createElement('input');input.type='radio';input.name='palette';input.value=key;
    const tile=document.createElement('span');
    const sample=document.createElement('span');sample.className='sample';
    ['a','b','c'].forEach((v,i)=>sample.style.setProperty('--'+v,palette.sample[i]));
    const name=document.createElement('span');name.className='name';name.textContent=palette.label;
    tile.append(sample,name);label.append(input,tile);list.append(label);
    input.addEventListener('change',()=>{if(input.checked)save({palette:key})});
  }
  function render() {
    $('enabled').checked=value.enabled;
    $('host').textContent=host||'Unsupported page';
    $('host').title=host;
    $('siteEnabled').disabled=!host;
    $('siteEnabled').checked=!!host&&!value.excludedHosts.includes(host);
    $('siteNote').textContent=!host?'Open a regular website to use site controls.':!value.enabled?'Globally paused.':value.excludedHosts.includes(host)?'Original website colours restored.':'Velocity theme enabled on this site.';
    list.querySelectorAll('input').forEach(i=>i.checked=i.value===value.palette);
    const palette=palettes[value.palette];
    palette.sample.forEach((color,i)=>document.documentElement.style.setProperty('--p'+(i+1),color));
    $('accent').value=value.customAccent||palette.accent;
  }
  // Serialize changes to avoid races between the colour picker and toggles.
  let saves=Promise.resolve();
  function save(patch) {
    value=settings({...value,...patch});render();
    saves=saves.then(()=>chrome.storage.local.set(patch)).then(()=>{
      status.textContent='Saved · applies to supported open websites';
    }).catch(async()=>{
      status.textContent='Could not save. Please retry.';
      try{value=settings(await chrome.storage.local.get(defaults));render()}catch{}
    });
  }
  try {
    const saved=await chrome.storage.local.get(defaults);
    // The Velocity shell supplies only the current web hostname to its bundled popup.
    host=new URLSearchParams(location.search).get('velocityHost')||'';
    if(host.length>253||/[\s/\\?#@]/.test(host))host='';
    value=settings(saved);render();
    $('enabled').addEventListener('change',e=>save({enabled:e.target.checked}));
    $('siteEnabled').addEventListener('change',e=>{
      if(!host)return;
      const excluded=new Set(value.excludedHosts);
      if(e.target.checked)excluded.delete(host);else excluded.add(host);
      save({excludedHosts:[...excluded]});
    });
    $('accent').addEventListener('change',e=>save({customAccent:e.target.value}));
    $('reset').addEventListener('click',()=>save({customAccent:''}));
    chrome.storage.onChanged.addListener((changes,area)=>{
      if(area!=='local')return;
      const patch={};for(const k of Object.keys(defaults))if(k in changes)patch[k]=changes[k].newValue;
      value=settings({...value,...patch});render();
    });
  } catch {
    $('host').textContent='Settings unavailable';
    status.textContent='Try closing and reopening the extension.';
    document.querySelectorAll('input,button').forEach(el=>el.disabled=true);
  }
})();
