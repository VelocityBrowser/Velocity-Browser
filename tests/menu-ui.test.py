# Optional developer test: pip install playwright; playwright install chromium
from playwright.sync_api import sync_playwright
from pathlib import Path
import os
p=Path(__file__).resolve().parent.parent/'ui/index.html'
with sync_playwright() as w:
 b=w.chromium.launch(executable_path=os.environ.get('CHROMIUM_PATH'),headless=True,args=['--no-sandbox'])
 pg=b.new_page(viewport={'width':1280,'height':800}); errors=[];pg.on('pageerror',lambda e:errors.append(str(e)))
 pg.add_init_script('window.commands=[];window.ipc={postMessage:s=>commands.push(JSON.parse(s))};')
 pg.evaluate('window.commands=[];window.ipc={postMessage:s=>commands.push(JSON.parse(s))};');pg.set_content(p.read_text());pg.evaluate('''window.state={active:1,tabs:[{id:1,title:'YouTube',url:'https://youtube.com/',zoom:100,back:true,forward:false},{id:2,title:'Rust Docs',url:'https://docs.rs/',zoom:100}],closed_count:1,panel:'',settings:{easy:{appearance:'dark',wallpaper:'none',dial_position:'auto',dial_names:true,big_tiles:false,speed_dial:true,widgets:false},search:'google',accent:'red',sidebar:true,restore:true,online_suggestions:true,reduce_motion:true,control:{memory_mb:512,sleep_minutes:5,ads:true,trackers:true,background:true,gaming:true}},bookmarks:[{title:'Rust',url:'https://rust-lang.org/'}],history:[{title:'Google',url:'https://google.com/'}],usage:{available:false}};renderState(state);''')
 pg.locator('#brand').click(); assert pg.locator('#mainmenu').is_visible(); assert pg.evaluate('commands.filter(c=>c.cmd!=="overlay").at(-1).cmd')=='main_menu'; assert pg.evaluate('commands.filter(c=>c.cmd!=="overlay").at(-1).open'); assert pg.evaluate('commands.filter(c=>c.cmd==="overlay").at(-1).rects.length')==1
 pg.get_by_role('button',name='Zoom in',exact=True).click();assert pg.evaluate('commands.filter(c=>c.cmd!=="overlay").at(-1).step')==1;assert pg.locator('#mainmenu').is_visible()
 pg.evaluate('state.tabs[0].zoom=110;renderState(state)');assert pg.locator('#mm-level').inner_text()=='110%'
 pg.get_by_role('button',name='Search tabs Ctrl+Space').click();pg.get_by_role('textbox',name='Search open tabs').fill('rust'); assert pg.locator('.mm-tab-results button').count()==1;pg.locator('.mm-tab-results button').click();assert pg.evaluate('commands.filter(c=>c.cmd!=="overlay").at(-1).id')==2;assert not pg.locator('#mainmenu').is_visible()
 pg.locator('#brand').click();pg.get_by_role('button',name='History ›').click();pg.get_by_role('button',name='Show all history Ctrl+H').click();assert pg.evaluate('commands.filter(c=>c.cmd!=="overlay").at(-1).name')=='history'
 pg.locator('#brand').click();pg.get_by_role('button',name='Find… Ctrl+F').click();pg.get_by_role('textbox',name='Find text on this page').fill('test');pg.get_by_role('button',name='Next',exact=True).click();assert pg.evaluate('commands.filter(c=>c.cmd!=="overlay").at(-1).query')=='test';pg.evaluate('velocityFindResult(commands.filter(c=>c.cmd!=="overlay").at(-1).request,true)');assert 'Match selected' in pg.locator('#mm-find-status').inner_text();pg.keyboard.press('Escape');assert not pg.locator('#mainmenu').is_visible()
 pg.locator('#brand').click();pg.get_by_role('button',name='Velocity Control',exact=True).click();assert pg.evaluate('commands.filter(c=>c.cmd!=="overlay").at(-1).name')=='performance'
 pg.locator('#brand').click();pg.get_by_role('button',name='New tab Ctrl+T').click();assert pg.evaluate('commands.filter(c=>c.cmd!=="overlay").at(-1).cmd')=='new'
 pg.locator('#brand').click();pg.mouse.click(700,65);assert not pg.locator('#mainmenu').is_visible()
 pg.locator('#brand').click();pg.get_by_role('button',name='Downloads Ctrl+J').click();assert pg.evaluate('commands.filter(c=>c.cmd!=="overlay").at(-1).cmd')=='downloads'
 pg.locator('#tabs .tab').first.click(button='right');assert pg.locator('#menu').is_visible();assert pg.evaluate('commands.filter(c=>c.cmd==="overlay").at(-1).rects.length')==1;pg.get_by_role('button',name='Duplicate tab',exact=True).click();assert pg.evaluate('commands.filter(c=>c.cmd!=="overlay").at(-1).cmd')=='duplicate'
 pg.evaluate('velocityDismissPopups()');pg.locator('#address').fill('you');assert pg.locator('#omnibox').is_visible();assert pg.evaluate('commands.filter(c=>c.cmd==="overlay").at(-1).rects.length')==1;pg.keyboard.press('Escape');assert not pg.locator('#omnibox').is_visible();assert pg.evaluate('commands.filter(c=>c.cmd==="overlay").at(-1).rects.length')==0
 pg.evaluate('velocityShortcut("tabs")');assert pg.locator('#mainmenu').is_visible();assert pg.get_by_role('textbox',name='Search open tabs').is_visible();pg.keyboard.press('Escape')
 pg.locator('#tabs .tab').first.drag_to(pg.locator('#tabs .tab').nth(1));assert pg.evaluate('commands.some(c=>c.cmd==="move_tab"&&c.id===1&&c.target===2)')
 pg.locator('#brand').click();assert pg.get_by_role('button',name='New private window Not yet').is_disabled();pg.get_by_role('button',name='Exit',exact=True).click();assert pg.evaluate('commands.filter(c=>c.cmd!=="overlay").at(-1).cmd')=='exit'
 pg.locator('#settings').click();assert pg.locator('#easy').is_visible();assert pg.evaluate('commands.filter(c=>c.cmd==="overlay").at(-1).rects.length')==1
 pg.get_by_label('Block ads',exact=True).uncheck();assert pg.evaluate('commands.filter(c=>c.cmd==="easy_setup").at(-1).control.ads')==False
 pg.get_by_label('Interface',exact=True).select_option('light');assert pg.evaluate('commands.filter(c=>c.cmd==="easy_setup").at(-1).easy.appearance')=='light'
 pg.keyboard.press('Escape');assert not pg.locator('#easy').is_visible()
 assert not errors,errors
 print('Menu UI integration checks passed (mocked Rust bridge, Chromium).');b.close()
