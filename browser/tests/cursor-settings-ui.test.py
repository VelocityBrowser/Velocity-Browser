# Chromium UI test with a mock native bridge. Native tab handling is in src/main.rs.
from pathlib import Path
from playwright.sync_api import sync_playwright
import os
with sync_playwright() as w:
    browser=w.chromium.launch(executable_path=os.environ.get('CHROMIUM_PATH','/usr/bin/chromium'),headless=True,args=['--no-sandbox'])
    pg=browser.new_page(viewport={'width':1400,'height':900});pg.set_default_timeout(3500)
    errors=[];pg.on('pageerror',lambda e:errors.append(str(e)))
    pg.evaluate('window.commands=[];window.ipc={postMessage:s=>commands.push(JSON.parse(s))}');pg.set_content((Path(__file__).resolve().parent.parent/'ui/index.html').read_text())
    pg.evaluate('''window.state={active:1,tabs:[{id:1,title:'YouTube',url:'https://www.youtube.com/',zoom:100}],panel:'',settings:{easy:{appearance:'dark',wallpaper:'grid',dial_position:'auto',dial_names:true,big_tiles:false,speed_dial:true,widgets:false},search:'google',accent:'green',sidebar:true,restore:true,online_suggestions:false,reduce_motion:true,control:{memory_mb:512,sleep_minutes:5,ads:true,trackers:true,background:true,gaming:true}},bookmarks:[],history:[],usage:{available:false},extensions:[],extension_pins:[]};renderState(state);''')
    pg.locator('#sidebar button[title="Settings"]').click();assert pg.evaluate('commands.some(c=>c.cmd==="panel"&&c.name==="settings")')
    # Simulate the new native state: original website remains and settings has a distinct ID.
    pg.evaluate('state.tabs.push({id:2,title:"Settings",url:"velocity://settings",zoom:100});state.active=2;state.panel="settings";renderState(state)')
    assert pg.locator('.tab').count()==2;assert pg.locator('#address').input_value()=='velocity://settings'
    slider=pg.get_by_role('slider',name='Cursor light size');toggle=pg.get_by_role('checkbox',name='Cursor light');glow=pg.locator('#cursor-glow')
    assert slider.input_value()=='110' and toggle.is_checked()
    slider.evaluate('(e)=>{e.value="180";e.dispatchEvent(new Event("input",{bubbles:true}));}')
    assert glow.evaluate('(e)=>e.offsetWidth')==180
    pg.mouse.move(900,400);pg.wait_for_function('document.getElementById("cursor-glow").style.transform.includes("810px, 310px")')
    slider.evaluate('(e)=>e.dispatchEvent(new Event("change",{bubbles:true}))');assert pg.evaluate('commands.some(c=>c.cmd==="cursor_glow"&&c.enabled&&c.size===180)')
    pg.evaluate('state.settings.cursor_glow=true;state.settings.cursor_glow_size=180;renderState(state)')
    toggle.uncheck();assert slider.is_disabled();assert pg.evaluate('commands.some(c=>c.cmd==="cursor_glow"&&!c.enabled&&c.size===180)')
    pg.mouse.move(850,300);assert not glow.evaluate('(e)=>e.classList.contains("visible")')
    pg.evaluate('state.settings.cursor_glow=false;renderState(state)');assert not toggle.is_checked() and slider.input_value()=='180'
    toggle.check();assert slider.is_enabled();pg.evaluate('state.settings.cursor_glow=true;renderState(state)');pg.mouse.move(900,400);pg.wait_for_function('document.getElementById("cursor-glow").classList.contains("visible")')
    pg.get_by_text('YouTube',exact=True).click();assert pg.evaluate('commands.some(c=>c.cmd==="select"&&c.id===1)')
    pg.evaluate('state.active=1;state.panel="";renderState(state)');assert pg.locator('#address').input_value()=='https://www.youtube.com/'
    pg.get_by_text('Settings',exact=True).click();assert pg.evaluate('commands.some(c=>c.cmd==="select"&&c.id===2)')
    pg.evaluate('state.active=2;state.panel="settings";renderState(state)');assert pg.get_by_role('slider',name='Cursor light size').input_value()=='180'
    assert not errors,errors
    print('Cursor size preview, saved preference UI, disable/enable and distinct settings tab UI passed (mocked native bridge).');browser.close()
