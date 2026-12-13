# UI integration using a mock native bridge; does not exercise Windows Credential Manager.
from pathlib import Path
from playwright.sync_api import sync_playwright
import os
p=Path(__file__).resolve().parent.parent/'ui/index.html'
with sync_playwright() as w:
    b=w.chromium.launch(executable_path=os.environ.get('CHROMIUM_PATH','/usr/bin/chromium'),headless=True,args=['--no-sandbox'])
    pg=b.new_page(viewport={'width':1400,'height':900});pg.set_default_timeout(3000);errors=[];pg.on('pageerror',lambda e:errors.append(str(e)))
    pg.evaluate('window.commands=[];window.ipc={postMessage:s=>commands.push(JSON.parse(s))}');pg.set_content(p.read_text())
    pg.evaluate('''window.state={active:1,tabs:[{id:1,title:'Store',url:'https://chromewebstore.google.com/detail/test/abcdefghijklmnopabcdefghijklmnop',zoom:100}],panel:'settings',settings:{easy:{appearance:'dark',wallpaper:'none',dial_position:'auto',dial_names:true,big_tiles:false,speed_dial:true,widgets:false},search:'google',accent:'red',sidebar:true,restore:true,online_suggestions:true,reduce_motion:true,password_autosave:false,general_autofill:false,control:{memory_mb:512,sleep_minutes:5,ads:true,trackers:true,background:true,gaming:true,youtube_ads:true}},bookmarks:[],history:[],usage:{available:false},logins:[],extensions:[],extension_pins:[],extension_manifests:{},extension_busy:false};renderState(state);''')
    assert pg.locator('#address').input_value()=='velocity://settings'
    pg.get_by_role('button',name='Autofill and passwords').click();pg.get_by_role('checkbox',name='Offer to save passwords').check();assert pg.evaluate('commands.some(x=>x.cmd==="password_options"&&x.autosave)')
    pg.get_by_role('textbox',name='Website').fill('https://example.com');pg.get_by_role('textbox',name='Username').fill('example');pg.locator('input[aria-label="Password"]').fill('fake-test-only');pg.get_by_role('button',name='Save login').click();assert pg.evaluate('commands.some(x=>x.cmd==="password_save"&&x.site==="https://example.com")');assert pg.locator('input[aria-label="Password"]').input_value()==''
    pg.evaluate('state.logins=[{id:"abc",site:"https://example.com",username:"example"}];renderState(state)');assert pg.get_by_text('https://example.com',exact=True).is_visible()
    pg.once('dialog',lambda d:d.accept());pg.get_by_role('button',name='Copy password').click();assert pg.evaluate('commands.some(x=>x.cmd==="password_copy"&&x.id==="abc")')
    pg.get_by_role('button',name='Privacy and security').click();pg.get_by_role('checkbox',name='Block advertisements').uncheck();assert pg.evaluate('commands.some(x=>x.cmd==="easy_setup"&&!x.control.ads)')
    pg.get_by_role('textbox',name='Search settings').fill('startup');assert pg.locator('.settings-link').count()==1;pg.get_by_role('button',name='On startup').click();pg.get_by_role('checkbox',name='Restore tabs on startup').uncheck();assert pg.evaluate('commands.some(x=>x.cmd==="settings"&&!x.restore)')
    pg.evaluate('state.panel="extensions";renderState(state)');assert pg.get_by_role('textbox',name='Chrome Web Store listing URL or extension ID').input_value().startswith('https://chromewebstore.google.com/detail/')
    pg.get_by_role('button',name='Download for Velocity').click();assert pg.evaluate('commands.some(x=>x.cmd==="extension_download"&&x.text.includes("chromewebstore"))')
    pg.get_by_role('button',name='Import signed CRX file').click();assert pg.evaluate('commands.some(x=>x.cmd==="extension_crx")');assert not errors,errors
    print('Settings, vault and CRX download UI integration checks passed (mocked native bridge).');b.close()
