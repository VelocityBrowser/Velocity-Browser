from pathlib import Path
from playwright.sync_api import sync_playwright
import os
with sync_playwright() as w:
    browser=w.chromium.launch(executable_path=os.environ.get('CHROMIUM_PATH','/usr/bin/chromium'),headless=True,args=['--no-sandbox'])
    pg=browser.new_page(viewport={'width':1400,'height':900});pg.set_default_timeout(4000)
    errors=[];pg.on('pageerror',lambda e:errors.append(str(e)))
    pg.evaluate('window.commands=[];window.ipc={postMessage:s=>commands.push(JSON.parse(s))}')
    pg.set_content((Path(__file__).resolve().parent.parent/'ui/index.html').read_text())
    pg.evaluate('''window.state={active:1,tabs:[{id:1,title:'YouTube',url:'https://www.youtube.com/',zoom:100}],panel:'',settings:{easy:{appearance:'dark',wallpaper:'grid',dial_position:'auto',dial_names:true,big_tiles:false,speed_dial:true,widgets:false},search:'google',accent:'green',sidebar:true,restore:true,online_suggestions:false,reduce_motion:true,control:{memory_mb:512,sleep_minutes:5,ads:true,trackers:true,background:true,gaming:true}},bookmarks:[],history:[],usage:{available:false},extensions:[],extension_pins:[],update:{version:'0.2.11',repo:'owner/velocity',status:'You are up to date.',busy:false,release:null}};renderState(state);''')
    assert not pg.locator('#update-button').is_visible()
    pg.evaluate('state.update.release={version:"0.2.12",notes:"<img src=x onerror=alert(1)>\\nNew features"};state.update.status="Update available";renderState(state)')
    assert pg.locator('#update-button').is_visible()
    assert pg.locator('#easy').is_visible()
    assert pg.locator('.update-notes').inner_text().endswith('New features')
    assert pg.locator('.update-notes img').count()==0
    pg.get_by_role('button',name='Download update').click()
    assert pg.evaluate('commands.some(c=>c.cmd==="update_download")')
    pg.get_by_role('button',name='Later').click()
    pg.evaluate('renderState(state)')
    assert not pg.locator('#easy').is_visible()
    pg.locator('#update-button').click();assert pg.locator('#easy').is_visible()
    pg.get_by_role('button',name='Later').click()
    pg.evaluate('state.tabs.push({id:2,title:"Settings",url:"velocity://settings",zoom:100});state.active=2;state.panel="settings";renderState(state)')
    pg.get_by_role('button',name='Update and recovery').click()
    assert pg.locator('#surface').get_by_text('Version v0.2.12 is available').is_visible()
    pg.locator('#surface').get_by_role('button',name='Check for updates').click();assert pg.evaluate('commands.some(c=>c.cmd==="update_check")')
    assert not errors,errors
    print('Update interface assertions passed',flush=True)
    browser.close()
