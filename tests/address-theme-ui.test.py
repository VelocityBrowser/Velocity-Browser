# Optional developer test: pip install playwright; playwright install chromium
from playwright.sync_api import sync_playwright
from pathlib import Path
import os
p=Path(__file__).resolve().parent.parent/'ui/index.html'
with sync_playwright() as w:
 b=w.chromium.launch(executable_path=os.environ.get('CHROMIUM_PATH'),headless=True,args=['--no-sandbox'])
 pg=b.new_page(viewport={'width':1500,'height':900});errors=[];pg.on('pageerror',lambda e:errors.append(str(e)))
 pg.evaluate('window.commands=[];window.ipc={postMessage:s=>commands.push(JSON.parse(s))};');pg.set_content(p.read_text());pg.evaluate('''window.state={active:1,tabs:[{id:1,title:'YouTube',url:'https://www.youtube.com/',zoom:100},{id:2,title:'New tab',url:'velocity://newtab',zoom:100}],closed_count:0,panel:'',settings:{easy:{appearance:'dark',wallpaper:'grid',dial_position:'auto',dial_names:true,big_tiles:false,speed_dial:true,widgets:true},search:'google',accent:'green',sidebar:true,restore:true,online_suggestions:false,reduce_motion:true,control:{memory_mb:512,sleep_minutes:5,ads:true,trackers:true,background:true,gaming:true}},bookmarks:[],history:[],usage:{available:false}};renderState(state);''')
 a=pg.locator('#address');a.click(position={'x':120,'y':12});assert a.evaluate('(e)=>[e.selectionStart,e.selectionEnd]')==[0,len('https://www.youtube.com/')]
 pg.keyboard.type('you');assert a.input_value()=='youtube.com/';assert a.evaluate('(e)=>[e.selectionStart,e.selectionEnd]')==[3,len('youtube.com/')]
 pg.keyboard.press('Space');assert a.input_value()=='you ';assert pg.evaluate('highlight')==-1
 pg.keyboard.type('are here');assert a.input_value()=='you are here';pg.keyboard.press('Enter');assert pg.evaluate('commands.filter(c=>c.cmd==="navigate").at(-1).text')=='you are here'
 pg.evaluate('state.active=2;renderState(state)');a.fill('');pg.keyboard.type('you');assert a.input_value()=='youtube.com/';pg.keyboard.press('Space');pg.keyboard.press('Space');assert a.input_value()=='you  ';pg.keyboard.type('test');assert a.input_value()=='you  test';pg.keyboard.press('Escape')
 for wall in ['grid','glow','carbon','none']:
  pg.evaluate('(wall)=>{state.settings.easy.wallpaper=wall;renderState(state)}',wall)
  bounds=pg.locator('.home-scene').bounding_box();surf=pg.locator('#surface').bounding_box();home=pg.locator('.home').bounding_box()
  assert abs(bounds['width']-surf['width'])<2 and bounds['height']>=surf['height']-2,(bounds,surf)
  assert home['width']<=890 and home['width']<bounds['width']
  if wall!='none':assert pg.locator('.home-scene').evaluate('(e)=>getComputedStyle(e).backgroundImage')!='none'
 pg.mouse.move(700,300);pg.wait_for_function('document.getElementById("cursor-glow").classList.contains("visible")');glow=pg.locator('#cursor-glow');assert glow.evaluate('(e)=>getComputedStyle(e).pointerEvents')=='none'
 assert glow.evaluate('(e)=>[e.offsetWidth,e.offsetHeight]')==[110,110]
 green=glow.evaluate('(e)=>getComputedStyle(e).backgroundImage');pg.evaluate('state.settings.accent="purple";renderState(state)');purple=glow.evaluate('(e)=>getComputedStyle(e).backgroundImage');assert green!=purple,(green,purple)
 pg.mouse.move(800,350);pg.wait_for_function('document.getElementById("cursor-glow").style.transform.includes("745px, 295px")');pg.evaluate('hideCursorGlow()');assert not glow.evaluate('(e)=>e.classList.contains("visible")')
 assert not errors,errors
 print('Address bar, full-window wallpapers and theme cursor UI checks passed (mocked Rust bridge, Chromium).');b.close()
