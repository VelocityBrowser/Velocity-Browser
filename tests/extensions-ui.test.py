# UI-only test with mocked native bridge, not a Windows/WebView2 smoke test.
from pathlib import Path
from playwright.sync_api import sync_playwright
import os
p=Path(__file__).resolve().parent.parent/'ui/index.html'
with sync_playwright() as w:
    b=w.chromium.launch(executable_path=os.environ.get('CHROMIUM_PATH','/usr/bin/chromium'),headless=True,args=['--no-sandbox'])
    page=b.new_page(viewport={'width':1280,'height':800});page.set_default_timeout(3000)
    errors=[];page.on('pageerror',lambda e:errors.append(str(e)))
    page.evaluate('window.commands=[];window.ipc={postMessage:s=>commands.push(JSON.parse(s))};');page.set_content(p.read_text())
    page.evaluate('''window.state={active:1,tabs:[{id:1,title:'Example',url:'https://example.com/',zoom:100}],panel:'',settings:{easy:{appearance:'dark',wallpaper:'none',dial_position:'auto',dial_names:true,big_tiles:false,speed_dial:true,widgets:false},search:'google',accent:'red',sidebar:true,restore:true,online_suggestions:true,reduce_motion:true,control:{memory_mb:512,sleep_minutes:5,ads:true,trackers:true,background:true,gaming:true}},bookmarks:[],history:[],usage:{available:false},extensions:[{id:'test-id',name:'Test extension',enabled:true}],extension_pins:[],extension_manifests:{},extension_busy:false};renderState(state);''')
    page.locator('#extension').click();assert page.locator('#easy').is_visible();assert page.get_by_text('Test extension',exact=True).is_visible()
    assert page.evaluate('commands.some(c=>c.cmd==="extension_refresh")')
    page.get_by_role('button',name='Manage extensions',exact=True).click();assert page.evaluate('commands.some(c=>c.cmd==="extension_manager")')
    page.evaluate('state.panel="extensions";renderState(state)');assert page.locator('#address').input_value()=='velocity://extensions'
    page.get_by_role('button',name='Load unpacked extension').click();assert page.evaluate('commands.some(c=>c.cmd==="extension_choose")')
    page.evaluate('state.extension_pending={name:"Review test",version:"1",path:"C:/test",permissions:["host_permissions: <all_urls>"]};renderState(state)');assert page.get_by_text('host_permissions: <all_urls>',exact=True).is_visible()
    page.get_by_role('button',name='Install this extension').click();assert page.evaluate('commands.some(c=>c.cmd==="extension_install")')
    page.get_by_role('button',name='Disable',exact=True).click();assert page.evaluate('commands.some(c=>c.cmd==="extension_enable"&&c.enabled===false)')
    page.get_by_role('button',name='Pin',exact=True).click();assert page.evaluate('commands.some(c=>c.cmd==="extension_pin")')
    page.evaluate('state.extension_pins=["test-id"];state.extension_pending=null;renderState(state)');assert page.locator('#pinned-extensions button').count()==1
    page.once('dialog',lambda dialog:dialog.accept());page.get_by_role('button',name='Remove extension',exact=True).click();assert page.evaluate('commands.some(c=>c.cmd==="extension_remove")')
    assert not errors,errors
    print('Extension UI integration checks passed (mocked native bridge).');b.close()
