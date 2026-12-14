from pathlib import Path
from playwright.sync_api import sync_playwright
import os
with sync_playwright() as w:
    browser=w.chromium.launch(executable_path=os.environ.get('CHROMIUM_PATH','/usr/bin/chromium'),headless=True,args=['--no-sandbox'])
    pg=browser.new_page(viewport={'width':1400,'height':900});pg.set_default_timeout(4000)
    errors=[];pg.on('pageerror',lambda e:errors.append(str(e)));pg.on('dialog',lambda d:d.accept())
    pg.evaluate('window.commands=[];window.ipc={postMessage:s=>commands.push(JSON.parse(s))}')
    pg.set_content((Path(__file__).resolve().parent.parent/'ui/index.html').read_text())
    pg.evaluate('''window.state={active:1,tabs:[{id:1,title:'Settings',url:'velocity://settings',zoom:100}],panel:'settings',settings:{easy:{appearance:'dark',wallpaper:'grid',dial_position:'auto',dial_names:true,big_tiles:false,speed_dial:true,widgets:false},search:'google',accent:'green',sidebar:true,restore:true,online_suggestions:false,reduce_motion:true,control:{memory_mb:512,sleep_minutes:5,ads:true,trackers:true,background:true,gaming:true}},bookmarks:[],history:[],usage:{available:false},extensions:[],extension_pins:[],update:{version:'0.2.12',repo:'owner/velocity',status:'You are up to date.',busy:false,release:null}};renderState(state);''')
    assert pg.locator('.tabsbar .version').inner_text()=='VELOCITY'
    pg.get_by_role('button',name='Import browser data').click()
    pg.get_by_role('combobox',name='Source browser').select_option('operagx')
    pg.get_by_role('checkbox',name='Import browsing history').uncheck()
    pg.locator('.settings-content').get_by_role('button',name='Import browser data').click()
    assert pg.evaluate('commands.some(c=>c.cmd==="import_profile"&&c.browser==="operagx"&&c.bookmarks&&!c.history)')
    pg.get_by_role('button',name='Import password CSV').click()
    assert pg.evaluate('commands.some(c=>c.cmd==="import_passwords")')
    assert not errors,errors
    print('Import UI assertions passed',flush=True)
    browser.close()
