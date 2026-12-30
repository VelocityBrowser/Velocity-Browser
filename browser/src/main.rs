#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod control;
mod youtube;
#[cfg(windows)] mod youtube_skip;
mod history;
mod sidebar;
mod spotify;
mod math_ai;
mod artwork;
mod local_mods;
mod public_mods;
mod layer;
mod extensions;
mod bundled_extensions;
mod store;
mod passwords;
mod bean_cat;
mod updates;
mod store_updates;
mod browser_import;
mod default_browser;
mod instance;
mod cad_files;
mod cad_import;
use std::time::{Instant, Duration};
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, collections::VecDeque, fs, io::Write, path::{Path, PathBuf}};
use url::Url;
use winit::{application::ApplicationHandler, dpi::{LogicalSize, PhysicalPosition, PhysicalSize}, event::WindowEvent, event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy}, window::{Fullscreen, ResizeDirection, Window, WindowId}};
use wry::{Rect, WebContext, WebView, WebViewBuilder, NewWindowResponse, PageLoadEvent};
#[cfg(target_os = "windows")]
use wry::WebViewBuilderExtWindows;

const HOME: &str = "velocity://newtab";
const SETTINGS_URL: &str = "velocity://settings";
const CAD_URL: &str = "velocity://cad";
const MODS_URL: &str = "velocity://mods";
const ONSHAPE_URL: &str = "https://cad.onshape.com/documents";
const CAD_JS: &str = concat!(
    include_str!("../ui/cad-mesh.js"), "\n",
    include_str!("../ui/cad-view.js"), "\n",
    include_str!("../ui/cad.js"), "\n"
);
const SETUP_URL: &str = "velocity://setup";
fn internal(url: &str) -> bool { matches!(url, HOME | SETTINGS_URL | SETUP_URL | CAD_URL | MODS_URL) }
fn reorder_apps(links:&mut Vec<SpeedDial>,id:&str,target:&str,after:bool)->bool{
    let Some(from)=links.iter().position(|d|d.id==id) else{return false};
    let Some(to)=links.iter().position(|d|d.id==target) else{return false};
    if from==to{return false;}
    let slot=to+usize::from(after)-usize::from(from<to);
    if slot==from{return false;}
    let item=links.remove(from);links.insert(slot,item);true
}
#[test]
fn reorder_sidebar_preserves_links(){
    let mut v:Vec<_>=["a","b","c"].into_iter().map(|id|SpeedDial{id:id.into(),title:id.into(),url:"https://example.org/".into(),colour:"#123456".into(),icon:None}).collect();
    assert!(reorder_apps(&mut v,"a","c",true));
    assert_eq!(v[2].id,"a");
    assert!(reorder_apps(&mut v,"a","b",false));
    assert!(!reorder_apps(&mut v,"b","missing",false));
    assert_eq!(v[0].id,"a");assert_eq!(v.len(),3);
}
fn base_panel(url: &str) -> String { match url { CAD_URL => "cad".into(), MODS_URL => "mods".into(), SETTINGS_URL => "settings".into(), SETUP_URL => "setup".into(), _ => String::new() } }
const SHELL_URL: &str = "velocityui://localhost/index.html";
const SHELL_WINDOWS_URL: &str = "http://velocityui.localhost/index.html";
const SHELL: &str = include_str!("../ui/index.html");
const BRAND_PNG: &[u8] = include_bytes!("../assets/velocity.png");
// Load the compiled ICO through Windows, preserving its alpha channel and AND mask.
// Avoid the runtime RGBA-to-HICON conversion on Windows.
#[cfg(windows)]
fn application_icon()->Option<winit::window::Icon>{
    use winit::platform::windows::IconExtWindows;
    winit::window::Icon::from_resource(1,None).ok()
}
#[cfg(not(windows))]
fn application_icon()->Option<winit::window::Icon>{
    winit::window::Icon::from_rgba(include_bytes!("../assets/velocity.rgba").to_vec(),64,64).ok()
}
fn branded_html(html:&str)->String {
    let logo=base64::Engine::encode(&base64::engine::general_purpose::STANDARD,BRAND_PNG);
    // Detached windows don't use the bundled icon map or CAD workspace.
    let mut page = html.replace("__VELOCITY_LOGO_DATA__", &logo)
        .replace("__VELOCITY_PUBLIC_VERSION__", env!("VELOCITY_PUBLIC_VERSION"));
    if page.contains("__VELOCITY_SITE_ICONS_JSON__") {
        let raw=include_str!(concat!(env!("OUT_DIR"),"/site-icons.json"));let icons:std::collections::BTreeMap<String,String>=serde_json::from_str(raw).unwrap_or_default();let icons=icons.into_iter().filter(|(k,v)|k.len()<80&&k.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'.'||b==b'-')&&v.len()<12000&&v.starts_with("data:image/png;base64,")&&v[22..].bytes().all(|b|b.is_ascii_alphanumeric()||b==b'+'||b==b'/'||b==b'=')).collect::<std::collections::BTreeMap<_,_>>();
        let encoded = serde_json::to_string(&icons).unwrap_or_else(|_| "{}".into());
        page = page.replace("__VELOCITY_SITE_ICONS_JSON__", &encoded);
    }
    if page.contains("/*__VELOCITY_CAD__*/") {
        page = page.replace("/*__VELOCITY_CAD__*/", CAD_JS);
    }
    page
}
const TOP: f64 = 91.;
const FRAME_GRIP:f64=10.;
fn frame_direction(edge:&str)->Option<ResizeDirection>{match edge{"n"=>Some(ResizeDirection::North),"ne"=>Some(ResizeDirection::NorthEast),"e"=>Some(ResizeDirection::East),"se"=>Some(ResizeDirection::SouthEast),"s"=>Some(ResizeDirection::South),"sw"=>Some(ResizeDirection::SouthWest),"w"=>Some(ResizeDirection::West),"nw"=>Some(ResizeDirection::NorthWest),_=>None}}
fn custom_frame(w:&Window)->bool{cfg!(windows)&&!w.is_decorated()}
fn frame_resizable(w:&Window)->bool{custom_frame(w)&&!w.is_maximized()&&w.fullscreen().is_none()}
// winit 0.30 on Windows computes WM_NCCALCSIZE for a maximized undecorated
// window from the monitor's *work area*, even when it is borderless fullscreen.
// Clear the maximized state before entering fullscreen (winit #4756), then
// restore it only AFTER exiting fullscreen. Also suppress the custom frame's
// one-pixel shadow margin for the entire fullscreen session.
struct FullscreenRestore { maximized:bool, shadow:bool }
fn enter_borderless(w:&Window,restore:&mut Option<FullscreenRestore>){
    if w.fullscreen().is_some(){return;}
    // Capture the original monitor before unmaximizing changes the window rect.
    let monitor=w.current_monitor();
    let maximized=w.is_maximized();
    let shadow=custom_frame(w);
    *restore=Some(FullscreenRestore{maximized,shadow});
    #[cfg(windows)]{
        use winit::platform::windows::WindowExtWindows;
        if maximized{w.set_maximized(false);}
        if shadow{w.set_undecorated_shadow(false);}
    }
    w.set_fullscreen(Some(Fullscreen::Borderless(monitor)));
}
fn exit_borderless(w:&Window,restore:&mut Option<FullscreenRestore>){
    w.set_fullscreen(None);
    if let Some(previous)=restore.take(){
        #[cfg(windows)]{
            use winit::platform::windows::WindowExtWindows;
            if previous.shadow{w.set_undecorated_shadow(true);}
            if previous.maximized{w.set_maximized(true);}
        }
    }
}
fn log_fullscreen_geometry(dir:&Path,w:&Window){
    if let Some(Fullscreen::Borderless(monitor))=w.fullscreen(){
        if let Some(m)=monitor.or_else(||w.current_monitor()){
            let client=w.inner_size();let target=m.size();
            startup_log(dir,&format!("Fullscreen native client {}x{}, monitor {}x{}, maximized={}",client.width,client.height,target.width,target.height,w.is_maximized()));
        }
    }
}
const DETACHED_HTML: &str = include_str!("../ui/detached.html");
const DETACHED_URL: &str = "velocityui://localhost/detached.html";
fn detached_url(s:&str)->bool{s==DETACHED_URL||s=="http://velocityui.localhost/detached.html"}
const DETACHED_TOP:f64=48.;
const SIDE: f64 = 54.;
const TAB_LIMIT: usize = 4096;
const LIVE_LIMIT: usize = 24;
const ADS_JS: &str = include_str!("../ui/adblock.js");
const PERF: &str = include_str!("../ui/performance.js");

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Entry { url: String, title: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
struct SavedTab { url: String, title: String, pinned: bool, #[serde(default)] group:Option<TabGroup> }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct TabGroup { id:String, name:String, colour:String, #[serde(default)] collapsed:bool }
const GROUP_COLOURS:&[&str]=&["red","orange","yellow","green","cyan","blue","purple","pink","grey"];
fn group_name(name:&str)->String{let clean:String=name.chars().filter(|c|!c.is_control()).take(40).collect();let clean=clean.trim();if clean.is_empty(){"Group".into()}else{clean.into()}}
fn group_colour(colour:&str)->String{if GROUP_COLOURS.contains(&colour){colour.into()}else{"red".into()}}
impl TabGroup {
    fn valid(&self)->bool{uuid::Uuid::parse_str(&self.id).is_ok()}
    fn sanitize(&mut self){self.name=group_name(&self.name);self.colour=group_colour(&self.colour);}
}
impl SavedTab { fn home() -> Self { Self { url: HOME.into(), title: "New tab".into(), pinned: false, group:None } } }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct Easy {
    minimal: bool, dock_hidden:bool, tab_alignment:String,
    minimal_view: std::collections::BTreeMap<String,bool>,
    q_clock:bool, q_notes:bool, q_tasks:bool,
    // Per-section horizontal/vertical anchors (thousandths) and zoom percent.
    layout: std::collections::BTreeMap<String,[i32;3]>,
    docks: [Vec<String>;3],
    hide_bean: bool,
    compact:bool, wallpaper_fit: String, wallpaper_dim:u8, home_brand:bool, home_search:bool, home_bookmarks:bool, home_mods:bool, appearance: String, wallpaper: String, dial_position: String, dial_names: bool, big_tiles: bool, speed_dial: bool, widgets: bool }
impl Default for Easy { fn default() -> Self { Self { minimal:true,  dock_hidden:false,tab_alignment:"centre".into(),minimal_view:Default::default(),q_clock:false,q_notes:false,q_tasks:false,layout:Default::default(),docks:Default::default(),hide_bean:false,compact:false, wallpaper_fit:"cover".into(), wallpaper_dim:35, home_brand:true, home_search:true, home_bookmarks:true, home_mods:true, appearance:"dark".into(), wallpaper:"none".into(), dial_position:"auto".into(), dial_names:true, big_tiles:false, speed_dial:true, widgets:false } } }
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct Settings { frame_theme: String, frame_colour: Option<String>, frame_radius: Option<u8>, ui_animations: bool, mods: VelMods, wallpaper_image:Option<String>, auto_updates: bool, cursor_glow: bool, cursor_glow_size: u16, password_autosave: bool, general_autofill: bool, vault_suggestions: bool, easy: Easy, search: String, restore: bool, accent: String, sidebar: bool, online_suggestions: bool, reduce_motion: bool, control: control::Control }
impl Default for Settings { fn default() -> Self { Self { frame_theme:"frost".into(),frame_colour:None,frame_radius:None,ui_animations:true,mods:VelMods::default(), wallpaper_image:None, auto_updates:true,cursor_glow:true,cursor_glow_size:110,password_autosave:true,general_autofill:true,vault_suggestions:true,easy: Easy::default(), search: "google".into(), restore: true, accent: "red".into(), sidebar: true, online_suggestions: true, reduce_motion: true, control: control::Control::default() } } }
// Built-in packs are local, data-only and allowlisted. No remote scripts, extensions,
 // or executable mod packages are loaded by this feature.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct VelMods { catalogue:Vec<local_mods::LocalMod>, installed:Vec<String>, active:Option<String>, base_accent:Option<String>, wallpaper:bool, sound:bool, live:bool }
impl Default for VelMods {
    fn default()->Self { Self {catalogue:vec![],installed:vec![],active:None,base_accent:None,wallpaper:true,sound:false,live:true} }
}
fn valid_accent(value:&str)->bool {
    matches!(value,"red"|"blue"|"purple"|"green") ||
        (value.len()==7 && value.starts_with('#') && value.as_bytes()[1..].iter().all(|b|b.is_ascii_hexdigit()))
}
fn valid_frame_colour(v:&str)->bool { v.len()==7 && v.starts_with('#') && v.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit) }
fn valid_frame_theme(value:&str)->bool { matches!(value,"classic"|"frost"|"midnight"|"aurora"|"satin"|"clean"|"obsidian"|"nebula"|"inferno"|"deep-ocean"|"emerald"|"titanium"|"amethyst"|"solar") }
impl Settings {
    fn normalize_appearance(&mut self) {
        if !valid_accent(&self.accent){self.accent="red".into();}
        if !valid_frame_theme(&self.frame_theme){self.frame_theme="frost".into();}
        self.frame_colour=self.frame_colour.take().filter(|v|valid_frame_colour(v));
        self.frame_radius=self.frame_radius.filter(|r|*r<=24);
        self.mods.catalogue.retain(|m|local_mods::valid_metadata(m)&&m.remote.as_ref().is_none_or(|r|r.valid()));
        self.mods.catalogue.truncate(public_mods::LIMIT+64);
        let mut seen=std::collections::HashSet::new();
        self.mods.catalogue.retain(|m|seen.insert(m.id.clone()));
        let valid:std::collections::HashSet<String>=self.mods.catalogue.iter().map(|m|m.id.clone()).collect();
        self.mods.installed.retain(|id|valid.contains(id));
        self.mods.installed.sort();self.mods.installed.dedup();
        if self.mods.base_accent.as_deref().is_some_and(|c|!valid_accent(c)){self.mods.base_accent=None;}
        if self.mods.active.as_ref().is_some_and(|id|!self.mods.installed.contains(id)){self.deactivate_mod();}
        if self.mods.active.is_none(){self.mods.base_accent=None;}
    }
    fn set_accent(&mut self,value:&str){
        if !valid_accent(value){return;}
        let value=value.to_ascii_lowercase();
        if self.accent!=value {
            if self.mods.active.is_some(){self.mods.base_accent=Some(value.clone());}
            self.accent=value;
        }
    }
    fn activate_mod(&mut self,id:&str){
        let Some(accent)=self.mods.catalogue.iter().find(|m|m.id==id).map(|m|m.accent.clone()) else{return;};
        if !self.mods.installed.iter().any(|p|p==id){self.mods.installed.push(id.into());}
        if self.mods.active.is_none(){self.mods.base_accent=Some(self.accent.clone());}
        self.mods.active=Some(id.into());self.accent=accent;self.mods.wallpaper=true;
    }
    fn deactivate_mod(&mut self){
        if self.mods.active.take().is_some(){
            if let Some(base)=self.mods.base_accent.take().filter(|c|valid_accent(c)){self.accent=base;}
        }
    }
    fn remove_mod(&mut self,id:&str){
        if self.mods.active.as_deref()==Some(id){self.deactivate_mod();}
        self.mods.installed.retain(|p|p!=id);
    }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct SpeedDial { id:String, title:String, url:String, colour:String, #[serde(default)] icon:Option<String> }
fn default_dials()->Vec<SpeedDial>{
    [("youtube","YouTube","https://www.youtube.com/","#e52335"),("discord","Discord","https://discord.com/app","#5865f2"),("google","Google","https://www.google.com/","#4285f4"),("twitch","Twitch","https://www.twitch.tv/","#9146ff"),("github","GitHub","https://github.com/","#444453"),("reddit","Reddit","https://www.reddit.com/","#ff4500")].into_iter().map(|(id,title,url,colour)|SpeedDial{id:id.into(),title:title.into(),url:url.into(),colour:colour.into(),icon:None}).collect()
}
fn dial_values(title:&str,raw:&str,colour:&str)->Result<(String,String,String),String>{
    let title=title.trim();let raw=raw.trim();
    if title.is_empty()||title.chars().count()>80{return Err("Enter a shortcut name of 1–80 characters.".into());}
    if raw.is_empty()||raw.len()>4096{return Err("Enter a valid website address.".into());}
    let input=if raw.contains("://"){raw.to_owned()}else{format!("https://{raw}")};
    let u=Url::parse(&input).map_err(|_|"Enter a valid website address.")?;
    if !matches!(u.scheme(),"https"|"http")||u.host_str().is_none()||!u.username().is_empty()||u.password().is_some(){return Err("Only HTTP and HTTPS website links are supported.".into());}
    if colour.len()!=7||!colour.starts_with('#')||!colour[1..].bytes().all(|b|b.is_ascii_hexdigit()){return Err("Choose a valid shortcut colour.".into());}
    Ok((title.to_owned(),u.to_string(),colour.to_ascii_lowercase()))
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Disk { sidebar_layout:u8, sidebar_hidden:Vec<String>, zoom_sites:std::collections::HashMap<String,u16>, sidebar_links:Option<Vec<SpeedDial>>, downloads:Vec<DownloadRow>, favicons:std::collections::HashMap<String,String>, speed_dials: Option<Vec<SpeedDial>>, setup_completed: Option<bool>, logins: Vec<passwords::Login>, settings: Settings, tabs: Vec<SavedTab>, active: usize, bookmarks: Vec<Entry>, history: Vec<Entry>, extension_pins: Vec<String>, bundled_web_themes_id: Option<String>, bundled_web_themes_opt_in_ready: bool, extension_manifests: std::collections::HashMap<String,extensions::Manifest> }
#[derive(Clone,Debug,Serialize,Deserialize)]
struct DownloadRow { id:String, url:String, path:String, status:String, #[serde(default)] received:i64, #[serde(default)] total:i64 }
impl DownloadRow { fn active(&self)->bool{matches!(self.status.as_str(),"Downloading"|"Paused")} }
fn trim_download_history(rows:&mut Vec<DownloadRow>){
    let mut terminal=0;
    rows.retain(|d|if d.active(){true}else{terminal+=1;terminal<=200});
}
struct Tab { youtube_watch:Option<String>, muted:bool, downloads:std::rc::Rc<std::cell::Cell<usize>>, navigation_epoch:u64, audio:bool, last_audio:Option<Instant>, favicon:Option<String>, favicon_origin:Option<String>, zoom: u16, id: u64, data: SavedTab, view: Option<WebView>, visible: Option<bool>, generation: u64, loading: bool, back: bool, forward: bool, error: Option<String>, last_active: Instant, sleeping: bool, pending: bool, low: bool, last_probe: Option<Instant> }
fn disposable_new_tab(t:&Tab,detached:bool,protected:bool)->bool{
    t.data.url==HOME&&!t.data.pinned&&t.view.is_none()&&!t.loading&&t.downloads.get()==0&&!detached&&!protected
}
impl Tab { fn new(id: u64, data: SavedTab) -> Self { Self { youtube_watch:None,muted:false,downloads:std::rc::Rc::new(std::cell::Cell::new(0)),navigation_epoch:0,audio:false,last_audio:None,favicon:None,favicon_origin:None,zoom: 100, id, data, view: None, visible: None, generation: 0, loading: false, back: false, forward: false, error: None, last_active: Instant::now(), sleeping: false, pending: false, low: false, last_probe: None } } }
#[derive(Deserialize, Debug)]
#[serde(tag="cmd", rename_all="snake_case")]
enum Command { Presented, SidebarMove{id:String,target:String,after:bool}, Spotify{action:String}, YoutubeLite, ModRefresh, ModImport, ModDelete{id:String}, ModActivate{id:String}, ModDeactivate, ModRemove{id:String}, ModOptions{wallpaper:bool,sound:bool,live:bool}, AccentColour{colour:String}, FrameAppearance{theme:String,animations:bool,#[serde(default)] colour:Option<String>,#[serde(default)] radius:Option<u8>}, MathAi{request:u64,text:String,model:String,image:bool,#[serde(default)] capture:bool}, MathFill{request:u64,page_key:String,answer:String}, MathScan{request:u64}, DownloadAction{id:String,action:String}, SidebarBuiltin{id:String}, ReaderSelection, SidebarToggle, SidebarAdd {title:String,url:String}, SidebarRemove{id:String}, SidebarOpen{url:String}, Reader, MuteTab{id:u64}, ChooseWallpaper, ClearWallpaper, ChooseDialIcon{id:String}, ClearDialIcon{id:String}, MakeDefaultBrowser, OpenDefaultApps, RefreshDefaultBrowser, VaultFill { tab:u64, id:String, origin:String, field:String }, OpenChatgpt, DialSave { id: Option<String>, title:String, url:String, colour:String }, DialRemove { id:String }, DialMove { id:String, target:String }, DialReset, SetupOpen, SetupSkip, SetupFinish { accent:String, appearance:String, search:String, ads:bool, trackers:bool, memory_mb:u32, youtube_saver:bool, youtube_pause_background:bool, cursor_glow:bool, auto_updates:bool, password_autosave:bool, general_autofill:bool, vault_suggestions:bool }, DetectProfiles, ImportDetected { id:String, bookmarks:bool, history:bool }, ImportProfile { browser: String, bookmarks: bool, history: bool }, ImportPasswords, ImportTabs, HistoryPage { page: usize, query: String }, UpdateCheck, UpdateDownload, UpdatePreference { enabled: bool }, UpdateInstall, CursorGlow { enabled: bool, size: u16 }, ExtensionDownload {text:String}, ExtensionCrx, PasswordSave {site:String,username:String,password:String}, PasswordCopy {id:String}, PasswordRemove {id:String}, PasswordOptions {autosave:bool,autofill:bool,vault_suggestions:bool}, ResetSettings, ExtensionRefresh, ExtensionChoose, ExtensionCancel, ExtensionInstall, ExtensionEnable {id:String,enabled:bool}, ExtensionRemove {id:String}, ExtensionPin{id:String}, ExtensionOpen{id:String,options:bool,#[serde(default)] anchor:Option<f64>}, ExtensionClose, ExtensionManager, EasySetup { easy: Easy, accent: String, sidebar: bool, online_suggestions: bool, reduce_motion: bool, control: control::Control }, Overlay { rects: Vec<[f64;4]> }, Duplicate { id:u64 }, MoveTab { id:u64, target:u64 }, GroupCreate{id:u64,name:String,colour:String}, GroupAssign{id:u64,group:Option<String>}, GroupEdit{group:String,name:String,colour:String}, GroupToggle{group:String}, GroupUngroup{group:String}, GroupNewTab{group:String}, DetachTab { id:u64, drag:bool }, Downloads, DownloadsFolder, MainMenu { open: bool }, Zoom { step: i8 }, Find { query: String, backwards: bool, request: u64 }, AdSkipCheck { request:u64 }, Print, Fullscreen, Exit, WindowMinimize, WindowMaximize, WindowClose, WindowDrag, WindowResize{edge:String}, Control { control: control::Control, reduce_motion: bool }, Ready, New, Select { id: u64 }, Close { id: u64 }, CloseNewTabs { #[serde(default)] keep_active:bool }, Navigate { text: String }, Back, Forward, Reload, Home, Reopen, Bookmark, RemoveBookmark { url: String }, RemoveHistory { index: usize, key: String }, ClearHistory, Panel { name: String }, Sleep, Pin { id: u64 }, Settings { search: String, restore: bool, accent: String, sidebar: bool, online_suggestions: bool, reduce_motion: bool }, Suggest { id: u64, query: String }, Omnibox { open: bool }, Open { url: String }, CloseOthers { id: u64 } }
#[derive(Debug)]
enum Event {
    SpotifyExternal(u64,String), SpotifyChanged(u64),
    #[cfg(windows)] PollSkip,
    #[cfg(windows)] VerifySkip(youtube_skip::Target),
    #[cfg(windows)] PressSkip(youtube_skip::Target,Instant,f64,f64),
    ModsRefreshed(Result<Vec<local_mods::LocalMod>,String>), ModDownloaded(String,Result<(),String>), CadFile(cad_files::Request), MathCapture(u64,u64,u64,u64,math_ai::Job,String,String,Result<Vec<u8>,String>), MathFilled(u64,u64,u64,u64,String), MathAiResult(u64,u64,u64,u64,Result<String,String>), MathScanResult(u64,u64,u64,u64,String), ExtensionPopupDismiss(u64), ExtensionPopupProbe(u64), ExtensionPopupMeasured(u64,[f64;2]), ExtensionPopupLink(u64,String), StoreInstallRequested(String,Option<String>), DownloadPrompt(String,String), DownloadPoll, WallpaperFocusPoll, DownloadStart(String,String,String), DownloadUpdate(String,i64,i64,&'static str,Option<PathBuf>), ZoomChanged(u64,u64,u16), ReaderText(u64,u64,String), AudioChanged(u64,u64,bool), Favicon(u64,u64,String,Option<String>), SiteFullscreen(u64,u64,bool), ExternalLaunchPending, DetachedUi(u64,DetachedCommand), LoginFocus(u64,u64,String,passwords::FocusHint), VaultFilled(u64,u64,bool), UpdateChecked(Result<Option<updates::Release>,String>), UpdateDownloaded(Result<PathBuf,String>), PackageReady(Result<extensions::Manifest,String>), ExtensionList(Result<Vec<extensions::Info>,String>), ExtensionDone(Result<(String,Option<(String,extensions::Manifest)>),String>), Shortcut(u64,u64,String), FindResult(u64, bool), AdSkipResult(u64,u64,u64,&'static str), Usage(control::Usage), SleepProbe(u64,u64,u64,String,bool,bool), YouTubeProbe(u64,u64,u64,String,u32), YouTubeSwitch(u64,u64,u64,String,Option<u32>), SuspendDone(u64,u64), Ui(Command), Suggestions(u64, String, Vec<String>), ShellLoaded, ShellTimeout, ShellError(String), NavigationChanged(u64,u64,bool), StartupPage(u64), StartupMaintenance, RefreshViewport, SaveSession, ProfilesDetected(Vec<browser_import::SourceProfile>), Loaded(u64, u64, bool, String), Title(u64, u64, String), Popup(u64, u64, String) }

#[derive(Debug,Deserialize)]
#[serde(tag="cmd",rename_all="snake_case")]
enum DetachedCommand { Ready, Back, Forward, Reload, Navigate{text:String}, Return }
struct DetachedWindow { toolbar:WebView, window:Window, site_fullscreen:bool, fullscreen_restore:Option<FullscreenRestore> }
// A native child WebView containing only the installed extension's own page.
// It is not a browsing tab and has no privileged shell IPC.
struct ExtensionPopup {
    view:WebView, id:String, token:u64, anchor:f64, size:[u32;2],
    probing:bool, running:std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl Drop for ExtensionPopup{
    fn drop(&mut self){self.running.store(false,std::sync::atomic::Ordering::Release);}
}
struct App {
    // Drop Store operations before the native window they are associated with.
    store_update: store_updates::StoreUpdater,
    // Webviews must be dropped before their contexts and parent window.
    spotify: Option<spotify::Panel>,
    tabs: Vec<Tab>, detached: std::collections::HashMap<u64,DetachedWindow>, chrome: Option<WebView>, extension_host: Option<WebView>, extension_popup:Option<ExtensionPopup>, context: WebContext, chrome_context: WebContext, window: Option<Window>,
    proxy: EventLoopProxy<Event>, dir: PathBuf, disk: Disk, active: u64, next: u64, ready: bool, presented: bool, session_save_pending: bool, wallpaper_focus_sent: std::cell::Cell<Option<bool>>,
    mods_refreshing:bool, mods_last:Option<Instant>, mod_download:Option<String>, mods_status:String,
    panel: String, closed: VecDeque<SavedTab>, notice: String, reader_text:String, zoom_dirty:bool,
    filter: control::Filter, usage: control::Usage, filter_errors: u64,
    extensions: Vec<extensions::Info>, extension_pending: Option<extensions::Manifest>, extension_status:String, extension_busy:bool, extension_activity: &'static str,
    source_profiles: Vec<browser_import::SourceProfile>, profiles_busy:bool, profiles_refresh_notice:bool,
    history_page: usize, history_query: String,
    update_staged: Option<PathBuf>, update_release: Option<updates::Release>, update_status: String, update_busy: bool, update_last: Option<Instant>,
    site_fullscreen:Option<(u64,u64,bool)>, fullscreen_restore:Option<FullscreenRestore>, main_hidden:bool, main_menu: bool, omnibox: bool, overlay: Vec<[f64;4]>, suggest_tx: std::sync::mpsc::Sender<(u64, String)>,
}
// Keyboard focus may belong to a child WebView2 HWND while Velocity is still
// the foreground application. Query the native top-level foreground window.
#[cfg(windows)]
fn wallpaper_foreground(window: &Window) -> bool {
    use wry::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::{GetForegroundWindow, GetAncestor, GA_ROOT, IsIconic, IsWindowVisible}};
    let Ok(handle) = window.window_handle() else { return false; };
    let RawWindowHandle::Win32(h) = handle.as_raw() else { return false; };
    let main = HWND(h.hwnd.get() as *mut std::ffi::c_void);
    unsafe {
        if IsIconic(main).as_bool() || !IsWindowVisible(main).as_bool() { return false; }
        let foreground = GetForegroundWindow();
        !foreground.0.is_null() && (foreground == main || GetAncestor(foreground, GA_ROOT) == main)
    }
}
#[cfg(not(windows))]
fn wallpaper_foreground(window: &Window) -> bool { window.has_focus() }
fn data_dir() -> PathBuf { std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("VelocityBrowser") }
fn write_profile(dir:&Path,disk:&Disk)->Result<(),String>{
    let bytes=serde_json::to_vec_pretty(disk).map_err(|e|e.to_string())?;
    let temp=dir.join(format!("state-{}.tmp",uuid::Uuid::new_v4()));
    let result=(||->Result<(),String>{
        let mut file=fs::OpenOptions::new().write(true).create_new(true).open(&temp).map_err(|e|e.to_string())?;
        file.write_all(&bytes).map_err(|e|e.to_string())?;
        file.sync_all().map_err(|e|e.to_string())?;
        drop(file);
        fs::rename(&temp,dir.join("state.json")).map_err(|e|e.to_string())?;
        Ok(())
    })();
    if result.is_err(){let _=fs::remove_file(&temp);}
    result
}
fn shell_url(s: &str) -> bool { s == SHELL_URL || s == SHELL_WINDOWS_URL }
static STARTED:std::sync::OnceLock<Instant>=std::sync::OnceLock::new();
fn startup_log(dir: &Path, msg: &str) {
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(dir.join("startup.log")) {
        let _ = writeln!(file, "[{} ms] {msg}",STARTED.get().map_or(0,|t|t.elapsed().as_millis()));
    }
}
fn sparx_site(s:&str)->bool{
    Url::parse(s).ok().is_some_and(|u|u.scheme()=="https"&&u.host_str().is_some_and(|h|h=="maths.sparx-learning.com"||h=="sparxmaths.uk"||h.ends_with(".sparxmaths.uk")))
}
fn web_origin(s:&str)->Option<String>{Url::parse(s).ok().filter(|u|matches!(u.scheme(),"http"|"https")).map(|u|u.origin().ascii_serialization())}
// Only a native same-document notification can update the committed SPA URL.
fn same_document_change(previous:&str,current:&str,loading:bool)->bool{
    !loading&&previous!=current&&allowed(current)&&web_origin(previous).is_some_and(|origin|web_origin(current).as_deref()==Some(origin.as_str()))
}
fn recently_audible(last:Option<Instant>)->bool{last.is_some_and(|t|t.elapsed()<Duration::from_secs(20))}
fn allowed(s: &str) -> bool { Url::parse(s).map(|u| matches!(u.scheme(), "http" | "https") && u.host_str().is_some()).unwrap_or(false) }
// Repair the idempotent native media controller when a website navigation
// finishes or an existing tab receives updated preferences.
fn ad_control_site(url:&str)->bool {
    Url::parse(url).ok().filter(|u|matches!(u.scheme(),"http"|"https")).and_then(|u|u.host_str().map(str::to_owned)).is_some_and(|h|h=="youtube.com"||h.ends_with(".youtube.com")||h=="netflix.com"||h=="www.netflix.com"||h=="www.youtube-nocookie.com"||h=="youtube-nocookie.com"||h=="twitch.tv"||h.ends_with(".twitch.tv"))
}
fn media_controls(settings:&Settings,url:&str)->String {
    let repair=if ad_control_site(url){ADS_JS}else{""};
    format!("{repair}\n{}",media_settings(settings))
}
fn media_settings(settings:&Settings)->String {
    let c=&settings.control;
    format!("window.__velocityAds && window.__velocityAds({},{},{},{},{},{});window.__velocityMotion && window.__velocityMotion({});",c.youtube_acceleration(),c.twitch_accel,c.twitch_ads,c.youtube_cosmetic(),c.youtube_skip,c.netflix_intro_skip,settings.reduce_motion)
}
fn target(s: &str, search: &str) -> Option<String> {
    let s = s.trim(); if s.is_empty() { return None; }
    if s == HOME { return Some(HOME.into()); }
    if allowed(s) { return Some(s.into()); }
    if !s.chars().any(char::is_whitespace) && !s.contains("://") {
        if let Ok(u) = Url::parse(&format!("https://{s}")) {
            if let Some(h) = u.host_str() { if h.contains('.') || h == "localhost" || h.starts_with('[') { return Some(u.into()); } }
        }
    }
    let base = match search { "brave" => "https://search.brave.com/search", "bing" => "https://www.bing.com/search", "duck" => "https://duckduckgo.com/", _ => "https://www.google.com/search" };
    let mut u = Url::parse(base).ok()?; u.query_pairs_mut().append_pair("q", s); Some(u.into())
}
fn suggestion_query(q: &str) -> bool {
    let q = q.trim();
    q.chars().count() >= 2 && q.chars().count() <= 150 && !q.chars().any(|c| c.is_control() || matches!(c, '.' | '/' | ':' | '@' | '\\' | '?' | '#'))
}
fn suggestion_worker(proxy: EventLoopProxy<Event>) -> std::sync::mpsc::Sender<(u64, String)> {
    let (tx, rx) = std::sync::mpsc::channel::<(u64, String)>();
    std::thread::spawn(move || {
        let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(2))).build().into();
        while let Ok(mut request) = rx.recv() {
            while let Ok(newer) = rx.try_recv() { request = newer; }
            let (id, query) = request;
            let mut url = Url::parse("https://suggestqueries.google.com/complete/search").expect("fixed URL");
            url.query_pairs_mut().append_pair("client", "firefox").append_pair("ie", "utf-8").append_pair("oe", "utf-8").append_pair("q", &query);
            let suggestions = agent.get(url.as_str()).call().ok().and_then(|mut response| response.body_mut().with_config().limit(65536).read_json::<serde_json::Value>().ok())
                .and_then(|v| v.get(1).and_then(|x| x.as_array()).map(|items| items.iter().filter_map(|x| x.as_str()).filter(|x| !x.chars().any(char::is_control)).take(6).map(|x| x.chars().take(200).collect::<String>()).collect::<Vec<_>>())).unwrap_or_default();
            let _ = proxy.send_event(Event::Suggestions(id, query, suggestions));
        }
    });
    tx
}
impl App {
    fn new(proxy: EventLoopProxy<Event>) -> Self {
        let dir = data_dir(); let _ = fs::create_dir_all(&dir);
        let previous:Option<Disk> = fs::read(dir.join("state.json")).ok().and_then(|b| serde_json::from_slice(&b).ok());
        let existing=previous.is_some();
        let mut disk=previous.unwrap_or_default();
        // Upgrades from older versions must not be mistaken for new installations.
        if disk.setup_completed.is_none(){disk.setup_completed=Some(existing && !std::env::args_os().any(|arg|arg=="--setup-after-install"));}
        if disk.speed_dials.is_none(){disk.speed_dials=Some(default_dials());}
        if let Some(links)=&mut disk.sidebar_links{links.retain(|d|!sparx_site(&d.url)&&!d.title.eq_ignore_ascii_case("Sparx Learning")&&!d.title.eq_ignore_ascii_case("Sparx Maths"));}
        sidebar::migrate(&mut disk);
        for d in &mut disk.downloads {if d.active(){d.status="Interrupted".into();}}
        if disk.favicons.len()>100{disk.favicons.clear();}disk.favicons.retain(|key,val|key.len()<4096&&val.len()<12000&&val.starts_with("data:image/png;base64,"));
        disk.settings.control.normalize();
        disk.settings.mods.catalogue.retain(|m|m.remote.is_some()||local_mods::available(&dir,&m.id));
        let ready_ids:std::collections::HashSet<_>=disk.settings.mods.catalogue.iter().filter(|m|public_mods::ready(&dir,m)).map(|m|m.id.clone()).collect();
        disk.settings.mods.installed.retain(|id|ready_ids.contains(id));
        disk.settings.normalize_appearance();
        disk.settings.cursor_glow_size=disk.settings.cursor_glow_size.clamp(40,240);
        let filter=control::Filter::default();filter.configure(&disk.settings.control);filter.refresh(dir.clone());
        let suggest_tx = suggestion_worker(proxy.clone());
        let mut app = Self { spotify:None,store_update:store_updates::StoreUpdater::default(),mods_refreshing:false,mods_last:None,mod_download:None,mods_status:String::new(),source_profiles:Vec::new(),profiles_busy:false,profiles_refresh_notice:false,history_page:0,history_query:String::new(),update_staged:None,update_release:None,update_status:String::new(),update_busy:false,update_last:None, tabs: vec![], detached:std::collections::HashMap::new(), chrome: None, extension_host:None, extension_popup:None, extensions:vec![],extension_pending:None,extension_status:String::new(),extension_busy:false,extension_activity:"", context: WebContext::new(Some(dir.join("profile"))), chrome_context: WebContext::new(Some(dir.join("interface"))), window: None, proxy, dir, disk, active: 0, next: 1, ready: false, presented:false, session_save_pending:false, wallpaper_focus_sent: std::cell::Cell::new(None), panel: String::new(), closed: VecDeque::new(), notice: String::new(), reader_text:String::new(), zoom_dirty:false, site_fullscreen:None, fullscreen_restore:None, main_hidden:false, main_menu: false, omnibox: false, overlay: vec![], suggest_tx, filter, usage: control::Usage::default(), filter_errors: 0 };
        let restore = if app.disk.settings.restore { app.disk.tabs.clone() } else { vec![] };
        for tab in restore.into_iter().take(TAB_LIMIT) { if internal(&tab.url) || allowed(&tab.url) { app.insert(tab); } }
        if app.tabs.is_empty() { app.insert(SavedTab::home()); }
        app.active = app.tabs[app.disk.active.min(app.tabs.len()-1)].id;
        if app.disk.setup_completed==Some(false){
            let id=if let Some(t)=app.tabs.iter().find(|t|t.data.url==SETUP_URL){t.id}else{app.insert(SavedTab{url:SETUP_URL.into(),title:"Welcome to Velocity".into(),pinned:false,group:None})};
            app.active=id;
        }
        app.normalize_groups();app.expand_active_group();app.panel=base_panel(&app.tabs[app.current()].data.url); app
    }
    fn insert(&mut self, mut data: SavedTab) -> u64 { if data.pinned{data.group=None;}else if let Some(g)=&mut data.group{if !g.valid(){data.group=None;}else{g.sanitize();if let Some(existing)=self.tabs.iter().filter_map(|t|t.data.group.as_ref()).find(|x|x.id==g.id){*g=existing.clone();}}}let id = self.next; self.next += 1; let mut tab=Tab::new(id,data);tab.favicon_origin=web_origin(&tab.data.url);tab.zoom=tab.favicon_origin.as_ref().and_then(|o|self.disk.zoom_sites.get(o)).copied().unwrap_or(100);tab.favicon=tab.favicon_origin.as_ref().and_then(|o|self.disk.favicons.get(o)).cloned();self.tabs.push(tab); id }
    // Keep all members contiguous without recreating their native webviews.
    fn normalize_groups(&mut self){
        let mut first=std::collections::HashMap::new();let mut order=std::collections::HashMap::new();
        for (i,t) in self.tabs.iter_mut().enumerate(){
            if t.data.pinned{t.data.group=None;}
            let key=if let Some(g)=&t.data.group{*first.entry(g.id.clone()).or_insert(i)}else{i};
            order.insert(t.id,(!t.data.pinned,key));
        }
        self.tabs.sort_by_key(|t|order[&t.id]);
    }
    fn group(&self,id:&str)->Option<TabGroup>{self.tabs.iter().filter_map(|t|t.data.group.as_ref()).find(|g|g.id==id).cloned()}
    fn expand_active_group(&mut self){
        let group=self.tabs.get(self.current()).and_then(|t|t.data.group.as_ref()).map(|g|g.id.clone());
        if let Some(id)=group{for t in &mut self.tabs{if let Some(g)=&mut t.data.group{if g.id==id{g.collapsed=false;}}}}
    }
    fn assign_group(&mut self,id:u64,group:Option<TabGroup>){
        if let Some(i)=self.index(id){if !self.tabs[i].data.pinned&&!self.detached.contains_key(&id){self.tabs[i].data.group=group;self.normalize_groups();self.expand_active_group();}}
    }
    fn toggle_group(&mut self,id:&str){
        let Some(group)=self.group(id) else{return;};
        let collapse=!group.collapsed;
        if collapse&&self.tabs[self.current()].data.group.as_ref().is_some_and(|g|g.id==id){
            let current=self.current();
            let outside=|t:&Tab| !self.detached.contains_key(&t.id)&&t.data.group.as_ref().is_none_or(|g|g.id!=id);
            let other=self.tabs.iter().skip(current+1).find(|t|outside(t)).or_else(||self.tabs[..current].iter().rev().find(|t|outside(t))).map(|t|t.id);
            let next=match other{Some(id)=>id,None if self.tabs.len()<TAB_LIMIT=>self.insert(SavedTab::home()),None=>return};
            self.select(next);
        }
        for t in &mut self.tabs{if let Some(g)=&mut t.data.group{if g.id==id{g.collapsed=collapse;}}}
    }
    fn index(&self, id: u64) -> Option<usize> { self.tabs.iter().position(|t| t.id == id) }
    fn current(&self) -> usize { self.index(self.active).unwrap_or(0) }
    // Winit can still report the maximised work area during a fullscreen transition.
    // Use the actual target monitor for borderless site fullscreen, never its taskbar-reduced area.
    fn viewport_size(w:&Window,reported:PhysicalSize<u32>,site_full:bool)->PhysicalSize<u32>{
        if site_full {
            if let Some(Fullscreen::Borderless(monitor))=w.fullscreen(){
                if let Some(m)=monitor.or_else(||w.current_monitor()){return m.size();}
            }
            if let Some(m)=w.current_monitor(){return m.size();}
        }
        reported
    }
    fn minimal_frame(&self)->bool {self.disk.settings.sidebar && self.disk.settings.easy.minimal}
    fn frame_top(&self)->f64 { if self.minimal_frame(){return if self.disk.settings.easy.compact {88.}else{98.};} if self.disk.settings.easy.compact {72.} else {TOP} }
    fn frame_side(&self)->f64 { if self.minimal_frame(){return if self.disk.settings.easy.dock_hidden {0.}else if self.disk.settings.easy.compact {54.}else{64.};} if self.disk.settings.easy.compact {42.} else {SIDE} }
    fn rect(&self,page:bool)->Rect{
        self.rect_at(page,self.window.as_ref().unwrap().inner_size())
    }
    fn rect_at(&self,page:bool,reported:PhysicalSize<u32>)->Rect{
        let w=self.window.as_ref().unwrap();let scale=w.scale_factor();
        let full=self.site_fullscreen.is_some();
        let size=Self::viewport_size(w,reported,full||w.fullscreen().is_some());
        let x = if page && !full && self.disk.settings.sidebar { (self.frame_side() * scale).round() as u32 } else { 0 };
        let y = if page && !full { (self.frame_top() * scale).round() as u32 } else { 0 };
        Rect { position: PhysicalPosition::new(x as i32, y as i32).into(), size: PhysicalSize::new(size.width.saturating_sub(x).max(1), size.height.saturating_sub(y).max(1)).into() }
    }
    // A popup never changes the native website bounds. The shell's native window
    // region consists of toolbar, sidebar, and the actual visible popup rectangles.
    fn layer(&self) {
        let (Some(c),Some(w))=(&self.chrome,&self.window) else{return};
        if self.site_fullscreen.is_some(){if let Some(d)=&self.spotify{d.show(false);}}
        let _=c.set_visible(self.site_fullscreen.is_none());
        if self.site_fullscreen.is_some(){return;}
        let page=if self.panel.is_empty(){self.tabs[self.current()].view.as_ref()}else{None};
        let size=w.inner_size();let scale=w.scale_factor();let width=size.width as i32;let height=size.height as i32;
        let top=(self.frame_top()*scale).round() as i32;let side=(self.frame_side()*scale).round() as i32;
        let mut boxes=vec![layer::BoxPx{left:0,top:0,right:width,bottom:top.min(height)}];
        if side>0 && self.disk.settings.sidebar {boxes.push(layer::BoxPx{left:0,top:0,right:side.min(width),bottom:height});}
        if frame_resizable(w){let edge=(FRAME_GRIP*scale).ceil() as i32;boxes.extend([layer::BoxPx{left:0,top:0,right:edge.min(width),bottom:height},layer::BoxPx{left:(width-edge).max(0),top:0,right:width,bottom:height},layer::BoxPx{left:0,top:(height-edge).max(0),right:width,bottom:height}]);}
        boxes.extend(self.overlay.iter().take(6).filter_map(|r|layer::physical(*r,scale,width,height)));
        let page=self.spotify_layer(&mut boxes,page,width,height,scale);
        if !layer::apply(c,page,&boxes){startup_log(&self.dir,"Native overlay layering failed (page remains usable)");}
        if let Some(p)=&self.extension_popup{layer::resize_bounds(&p.view,self.extension_bounds(p.anchor,p.size));layer::raise(&p.view);}
    }
    fn leave_site_fullscreen(&mut self) {
        if let Some((id,generation,was_fullscreen))=self.site_fullscreen.take(){
            if let Some(i)=self.index(id){if self.tabs[i].generation==generation{if let Some(v)=&self.tabs[i].view{let _=v.evaluate_script("if(document.fullscreenElement)document.exitFullscreen().catch(()=>{});");}}}
            if !was_fullscreen{if let Some(w)=&self.window{exit_borderless(w,&mut self.fullscreen_restore);}}
            self.resize();self.refresh_viewport_later();
        }
    }
    fn site_fullscreen_changed(&mut self,id:u64,generation:u64,on:bool){
        if on{self.close_extension_popup();}
        let Some(i)=self.index(id) else{return;};
        if self.tabs[i].generation!=generation||self.tabs[i].view.is_none(){return;}
        if let Some(d)=self.detached.get_mut(&id){
            if d.site_fullscreen==on{return;}
            d.site_fullscreen=on;
            if on{enter_borderless(&d.window,&mut d.fullscreen_restore);}else{exit_borderless(&d.window,&mut d.fullscreen_restore);}
            self.resize_detached(id);self.refresh_viewport_later();
            return;
        }
        if !on{
            if self.site_fullscreen.is_some_and(|(a,b,_)|a==id&&b==generation){self.leave_site_fullscreen();}
            return;
        }
        if id!=self.active||!self.panel.is_empty()||self.main_hidden{
            if let Some(v)=&self.tabs[i].view{let _=v.evaluate_script("if(document.fullscreenElement)document.exitFullscreen().catch(()=>{});");}
            return;
        }
        if self.site_fullscreen.is_some(){return;}
        let Some(w)=&self.window else{return;};
        self.site_fullscreen=Some((id,generation,w.fullscreen().is_some()));
        enter_borderless(w,&mut self.fullscreen_restore);
        self.main_menu=false;self.omnibox=false;self.overlay.clear();
        if let Some(c)=&self.chrome{let _=c.evaluate_script("window.velocityDismissPopups && window.velocityDismissPopups();");}
        self.resize();self.refresh_viewport_later();
        if let Some(v)=&self.tabs[i].view{let _=v.focus();}
    }
    fn set_omnibox(&mut self, open: bool) { self.omnibox=open; }
    fn set_main_menu(&mut self, open: bool) { self.main_menu=open; }
    fn sync_window_frame(&self){if let (Some(w),Some(c))=(&self.window,&self.chrome){let state=serde_json::json!({"custom":custom_frame(w),"maximized":w.is_maximized(),"fullscreen":w.fullscreen().is_some()});let _=c.evaluate_script(&format!("window.velocityWindowFrame && window.velocityWindowFrame({state});"));}}
    fn resize(&self){if let Some(w)=&self.window{self.resize_at(w.inner_size());}}
    fn resize_at(&self,reported:PhysicalSize<u32>){
        if reported.width==0||reported.height==0{return;}
        if let Some(c)=&self.chrome{layer::resize_bounds(c,self.rect_at(false,reported));}
        let r=self.rect_at(true,reported);
        if self.spotify_visible() {
            if let (Some(d),Some(w))=(&self.spotify,&self.window) {
                let size=Self::viewport_size(w,reported,w.fullscreen().is_some());
                let bounds=self.spotify_bounds(size.width,size.height,w.scale_factor());
                let width=bounds.size.to_physical::<u32>(1.0).width;
                layer::resize_bounds(&d.view,bounds);
                d.fit(width,w.scale_factor());
            }
        }
        for t in &self.tabs{
            if !self.detached.contains_key(&t.id){
                if let Some(v)=&t.view{
                    if self.site_fullscreen.is_some()&&t.id==self.active{
                        layer::fullscreen_bounds(v,r);
                    }else{layer::resize_bounds(v,r);}
                }
            }
        }
        self.layer();self.sync_window_frame();
    }
    fn refresh_viewport_later(&self){
        // Reconcile once more after the native borderless transition has settled.
        let p=self.proxy.clone();
        std::thread::spawn(move||{std::thread::sleep(Duration::from_millis(80));let _=p.send_event(Event::RefreshViewport);});
    }
    fn sync_detached(&self){
        for (id,d) in &self.detached {
            if let Some(i)=self.index(*id){let t=&self.tabs[i];
                d.window.set_title(&format!("{} — Velocity",t.data.title));
                let data=serde_json::json!({"url":t.data.url,"back":t.back,"forward":t.forward,"accent":self.disk.settings.accent});
                let _=d.toolbar.evaluate_script(&format!("window.velocityDetached && window.velocityDetached({data});"));
            }
        }
    }
    fn detached_rect(w:&Window,toolbar:bool)->Rect{
        let size=w.inner_size();let top=(DETACHED_TOP*w.scale_factor()).round() as u32;
        Rect{position:PhysicalPosition::new(0,if toolbar{0}else{top as i32}).into(),size:PhysicalSize::new(size.width.max(1),if toolbar{top.min(size.height).max(1)}else{size.height.saturating_sub(top).max(1)}).into()}
    }
    fn resize_detached(&self,id:u64){
        if let (Some(d),Some(i))=(self.detached.get(&id),self.index(id)){
            layer::resize_bounds(&d.toolbar,Self::detached_rect(&d.window,true));
            let _=d.toolbar.set_visible(!d.site_fullscreen);
            if let Some(v)=&self.tabs[i].view{
                if d.site_fullscreen{
                    let size=Self::viewport_size(&d.window,d.window.inner_size(),true);
                    layer::fullscreen_bounds(v,Rect{position:PhysicalPosition::new(0,0).into(),size:PhysicalSize::new(size.width.max(1),size.height.max(1)).into()});
                }else{layer::resize_bounds(v,Self::detached_rect(&d.window,false));}
            }
        }
    }
    #[cfg(windows)]
    fn detach_tab(&mut self,el:&ActiveEventLoop,id:u64,drag:bool)->Result<(),String>{
        if self.site_fullscreen.is_some(){return Err("Exit fullscreen before moving a tab.".into());}
        use wry::{WebViewExtWindows,raw_window_handle::{HasWindowHandle,RawWindowHandle}};
        use windows::Win32::{Foundation::POINT,UI::WindowsAndMessaging::GetCursorPos};
        if self.detached.contains_key(&id){return Ok(());}
        let i=self.index(id).ok_or("Tab no longer exists.")?;
        if !allowed(&self.tabs[i].data.url){return if drag{Ok(())}else{Err("Open a website before moving this tab into a new window.".into())};}
        if self.detached.len()>=12{return Err("Close a detached window before opening another.".into());}
        let main=self.window.as_ref().ok_or("Main window not ready.")?;
        let mut cursor=POINT::default();
        let has_cursor=unsafe{GetCursorPos(&mut cursor)}.is_ok();
        if drag {
            if !has_cursor{return Ok(());}
            let origin=main.inner_position().map_err(|e|e.to_string())?;let size=main.inner_size();let scale=main.scale_factor();
            let x=i64::from(cursor.x)-i64::from(origin.x);let y=i64::from(cursor.y)-i64::from(origin.y);let pad=(24.*scale).round() as i64;
            if x>=-pad && x<=i64::from(size.width)+pad && y>=-pad && y<=(45.*scale).round() as i64+pad{return Ok(());}
        }
        self.ensure(i);
        if self.tabs[i].view.is_none(){return Err("Website renderer is unavailable.".into());}
        use winit::platform::windows::WindowAttributesExtWindows;
        let mut attrs=Window::default_attributes().with_title("Velocity").with_window_icon(application_icon()).with_taskbar_icon(application_icon()).with_inner_size(LogicalSize::new(1050.,720.)).with_min_inner_size(LogicalSize::new(480.,320.)).with_visible(false);
        if has_cursor{attrs=attrs.with_position(PhysicalPosition::new(cursor.x.saturating_sub(120),cursor.y.saturating_sub(24)));}
        let window=el.create_window(attrs).map_err(|e|e.to_string())?;
        let handle=window.window_handle().map_err(|e|e.to_string())?;
        let RawWindowHandle::Win32(hwnd)=handle.as_raw() else{return Err("Unsupported window handle.".into());};
        let p=self.proxy.clone();
        let toolbar=WebViewBuilder::new_with_web_context(&mut self.chrome_context)
            .with_custom_protocol("velocityui".into(),move |_,req|{
                let valid=req.method()==wry::http::Method::GET&&req.uri().path()=="/detached.html";
                wry::http::Response::builder().status(if valid{200}else{404}).header("Content-Type","text/html; charset=utf-8").header("Cache-Control","no-store").body(if valid{Cow::Owned(branded_html(DETACHED_HTML).into_bytes())}else{Cow::Borrowed(&b"Not found"[..])}).expect("static response")
            }).with_url(DETACHED_URL).with_bounds(Self::detached_rect(&window,true)).with_visible(true).with_focused(false)
            .with_navigation_handler(|u|detached_url(&u)||u=="about:blank")
            .with_new_window_req_handler(|_,_|NewWindowResponse::Deny)
            .with_ipc_handler(move |req|{if detached_url(&req.uri().to_string())&&req.body().len()<8192{if let Ok(cmd)=serde_json::from_str::<DetachedCommand>(req.body()){let _=p.send_event(Event::DetachedUi(id,cmd));}}})
            .build_as_child(&window).map_err(|e|e.to_string())?;
        let t=&mut self.tabs[i];
        let v=t.view.as_ref().ok_or("Website renderer is unavailable.")?;
        v.reparent(hwnd.hwnd.get()).map_err(|e|e.to_string())?;
        control::resume(v);control::low(v,false);t.sleeping=false;t.pending=false;t.low=false;t.last_active=Instant::now();t.last_probe=None;
        layer::resize_bounds(&v,Self::detached_rect(&window,false));t.visible=None;let _=v.set_visible(true);
        self.tabs[i].data.group=None;self.normalize_groups();
        self.detached.insert(id,DetachedWindow{toolbar,window,site_fullscreen:false,fullscreen_restore:None});
        if id==self.active{
            let other=self.tabs.iter().find(|t|!self.detached.contains_key(&t.id)).map(|t|t.id);
            self.active=match other{Some(id)=>id,None=>self.insert(SavedTab::home())};
            self.panel=base_panel(&self.tabs[self.current()].data.url);
        }
        self.show(false);self.save();self.sync();
        if let Some(d)=self.detached.get(&id){d.window.set_visible(true);d.window.focus_window();}
        Ok(())
    }
    #[cfg(not(windows))]
    fn detach_tab(&mut self,_:&ActiveEventLoop,_:u64,_:bool)->Result<(),String>{Err("Detached tabs currently require Windows.".into())}
    #[cfg(windows)]
    fn return_tab(&mut self,id:u64)->Result<(),String>{
        use wry::{WebViewExtWindows,raw_window_handle::{HasWindowHandle,RawWindowHandle}};
        let i=self.index(id).ok_or("Tab no longer exists.")?;
        let main=self.window.as_ref().ok_or("Main window not ready.")?;
        let handle=main.window_handle().map_err(|e|e.to_string())?;
        let RawWindowHandle::Win32(hwnd)=handle.as_raw() else{return Err("Unsupported window handle.".into());};
        self.tabs[i].view.as_ref().ok_or("Website renderer unavailable.")?.reparent(hwnd.hwnd.get()).map_err(|e|e.to_string())?;
        self.detached.remove(&id);
        self.tabs[i].visible=None;
        self.select(id);self.resize();self.save();self.sync();
        self.main_hidden=false;if let Some(w)=&self.window{w.set_visible(true);w.focus_window();}
        Ok(())
    }
    #[cfg(not(windows))]
    fn return_tab(&mut self,_:u64)->Result<(),String>{Err("Detached tabs currently require Windows.".into())}
    fn close_detached(&mut self,el:&ActiveEventLoop,id:u64){
        self.close(id);self.save();self.sync();
        if self.main_hidden&&self.detached.is_empty(){self.normal_exit(el);}
    }
    fn close_main(&mut self,el:&ActiveEventLoop){
        self.spotify=None;
        self.leave_site_fullscreen();
        if self.detached.is_empty(){self.normal_exit(el);}
        else{self.save();self.main_hidden=true;if let Some(w)=&self.window{w.set_visible(false);}}
    }
    fn detached_action(&mut self,id:u64,cmd:DetachedCommand){
        if !self.detached.contains_key(&id){return;}
        if matches!(&cmd,DetachedCommand::Return){if let Err(e)=self.return_tab(id){self.notice=e;self.sync();}return;}
        if let Some(i)=self.index(id){
            if let Some(v)=&self.tabs[i].view{match cmd{
                DetachedCommand::Ready=>{},
                DetachedCommand::Back=>{let _=v.go_back();},
                DetachedCommand::Forward=>{let _=v.go_forward();},
                DetachedCommand::Reload=>{let _=v.reload();},
                DetachedCommand::Navigate{text}=>{if let Some(url)=target(&text,&self.disk.settings.search).filter(|u|allowed(u)){let _=v.load_url(&url);}},
                DetachedCommand::Return=>{},
            }}
        }
        self.sync_detached();
    }
    fn save(&mut self) { let _=self.save_checked(); }
    // New/select can update immediately; batch adjacent session-only writes instead of
    // fsyncing the complete profile on the interactive tab-opening path.
    fn schedule_session_save(&mut self){
        if self.session_save_pending{return;}
        self.session_save_pending=true;
        let p=self.proxy.clone();
        std::thread::spawn(move||{std::thread::sleep(Duration::from_millis(300));let _=p.send_event(Event::SaveSession);});
    }
    fn save_checked(&mut self)->bool {
        self.disk.active = self.current(); self.disk.tabs = self.tabs.iter().map(|t| t.data.clone()).collect();
        if let Err(e)=write_profile(&self.dir,&self.disk){
            startup_log(&self.dir,&format!("Profile save failed: {e}"));
            let warning="Could not save local browser data. Keep Velocity open and check available disk space and folder permissions.";
            if !self.notice.contains(warning){if !self.notice.is_empty(){self.notice.push_str(" · ");}self.notice.push_str(warning);}
            return false;
        }
        true
    }
    fn normal_exit(&mut self,el:&ActiveEventLoop) {
        let saved=self.save_checked();
        if saved && updates::signed_updates_configured() && self.disk.settings.auto_updates && !self.update_busy {
            if let (Some(r),Some(path))=(&self.update_release,&self.update_staged) {
                if r.direct {
                    if let Err(e)=updates::install_after_exit(r,path,false) {
                        startup_log(&self.dir,&format!("Automatic update deferred: {e}"));
                    }
                }
            }
        }
        el.exit();
    }
    fn ready_update_message(&self)->String {
        if self.disk.settings.auto_updates && self.update_release.as_ref().is_some_and(|r|r.direct) {
            "Update ready. Restart now or close Velocity to apply it automatically.".into()
        } else {"Update ready. Restart when convenient.".into()}
    }
    fn wallpaper_is_active(&self) -> bool {
        !self.main_hidden && self.window.as_ref().is_some_and(wallpaper_foreground)
    }
    fn sync_wallpaper_focus(&self) {
        if !self.ready { return; }
        let Some(c) = &self.chrome else { return; };
        let active = self.wallpaper_is_active();
        if self.wallpaper_focus_sent.get() == Some(active) { return; }
        if c.evaluate_script(&format!("window.velocityWallpaperFocus && window.velocityWallpaperFocus({active});")).is_ok() {
            self.wallpaper_focus_sent.set(Some(active));
        }
    }
    fn sync(&self) {
        if !self.ready { return; }
        let Some(c) = &self.chrome else { return; };
        self.sync_detached();self.sync_window_frame();
        self.sync_wallpaper_focus();
        let tabs: Vec<_> = self.tabs.iter().filter(|t|!self.detached.contains_key(&t.id)).map(|t| serde_json::json!({"audio":t.audio,"muted":t.muted,"favicon":t.favicon,"id":t.id,"zoom":t.zoom,"url":t.data.url,"title":t.data.title,"pinned":t.data.pinned,"group":t.data.group,"empty_new_tab":self.empty_new_tab(t),"loading":t.loading,"sleeping":t.sleeping || (t.view.is_none() && !internal(&t.data.url)),"suspended":t.sleeping,"back":t.back,"forward":t.forward,"error":t.error})).collect();
        let (ads,trackers)=self.filter.counts();
        let (history_page,history_total,history_rows) = if self.panel=="history" {
            history::page(&self.disk.history, &self.history_query, self.history_page)
        } else { (0,0,Vec::new()) };
        let mut data = serde_json::json!({"wallpaper_window_active":self.wallpaper_is_active(),"sidebar_hidden":self.disk.sidebar_hidden,"sidebar_links":self.disk.sidebar_links,"downloads":self.disk.downloads,"reader_text":if self.panel=="reader"{self.reader_text.as_str()}else{""},"default_browser":if self.panel=="settings"{default_browser::status()}else{"unknown"},"speed_dials":self.disk.speed_dials,"dial_favicons":self.disk.favicons,"setup_completed":self.disk.setup_completed,"source_profiles":self.source_profiles,"profiles_busy":self.profiles_busy,"history_page":history_page,"history_query":self.history_query,"history_total":history_total,"history_rows":history_rows,"history_count":self.disk.history.len(),"tabs":tabs,"closed_count":self.closed.len(),"active":self.active,"panel":self.panel,"settings":self.disk.settings,"history":self.disk.history.iter().take(500).collect::<Vec<_>>()});
        let more = serde_json::json!({"mods_status":self.mods_status,"mods_refreshing":self.mods_refreshing,"mod_download":self.mod_download,"bookmarks":self.disk.bookmarks,"notice":self.notice,"usage":self.usage,"filter_errors":self.filter_errors,"ads":ads,"trackers":trackers,"extensions":self.extensions,"extension_pins":self.disk.extension_pins,"extension_manifests":self.disk.extension_manifests,"extension_pending":self.extension_pending,"extension_popup":self.extension_popup.as_ref().map(|p|p.id.as_str()),"extension_status":self.extension_status,"extension_activity":self.extension_activity,"extension_busy":self.extension_busy,"logins":self.disk.logins});
        let update = serde_json::json!({"release":self.update_release,"status":self.update_status,"busy":self.update_busy,"staged":self.update_staged.is_some(),"signed":updates::signed_updates_configured(),"store_managed":updates::store_managed(),"store_available":self.store_update.available(),"repo":updates::repo(),"version":env!("VELOCITY_PUBLIC_VERSION")} );
        if let (Some(target),serde_json::Value::Object(extra))=(data.as_object_mut(),more){
            target.extend(extra);
            target.insert("update".to_string(),update);
            let spotify=self.spotify.as_ref().map(|d|serde_json::json!({
                "open":self.spotify_visible(),"wide":d.wide,
                "host":d.view.url().ok().as_deref().and_then(spotify::host).unwrap_or("open.spotify.com")
            }));
            target.insert("spotify".into(),serde_json::json!(spotify));
            let mode = self.tabs.get(self.current()).filter(|t| self.panel.is_empty() && !t.loading && t.view.is_some())
                .map(|t| youtube::mode(&t.data.url)).unwrap_or("");
            target.insert("youtube_mode".into(), serde_json::Value::from(mode));
        }
        if let Err(e) = c.evaluate_script(&format!("window.renderState && window.renderState({data});")) { startup_log(&self.dir, &format!("Interface update failed: {e}")); }
    }
    fn refresh_navigation(&mut self,id:u64,generation:u64,same_document:bool){
        let Some(i)=self.index(id) else{return;};
        let t=&mut self.tabs[i];
        if t.generation!=generation{return;}
        let Some(v)=&t.view else{return;};
        let back=v.can_go_back().unwrap_or(t.back);
        let forward=v.can_go_forward().unwrap_or(t.forward);
        let mut changed=t.back!=back||t.forward!=forward;
        t.back=back;t.forward=forward;
        let mut save=false;
        if same_document{
            if let Ok(url)=v.url(){
                if same_document_change(&t.data.url,&url,t.loading){
                    t.navigation_epoch=t.navigation_epoch.wrapping_add(1);t.last_probe=None;
                    let title=control::navigation_title(v).filter(|s|!s.trim().is_empty()).map(|s|s.chars().take(300).collect::<String>()).unwrap_or_else(||url.clone());
                    t.data.url=url.clone();t.data.title=title.clone();
                    self.disk.history.retain(|h|h.url!=url);self.disk.history.insert(0,Entry{url,title});
                    changed=true;save=true;
                }
            }
        }
        if save{self.schedule_session_save();}
        if changed{self.sync();}
    }
    fn ensure(&mut self, i: usize) {
        if internal(&self.tabs[i].data.url) || self.tabs[i].view.is_some() { return; }
        if self.tabs.iter().filter(|t|t.view.is_some()).count()>=LIVE_LIMIT {self.tabs[i].error=Some("Live tab budget reached (24). Close a loaded tab or allow inactive tabs to unload, then retry. Your URL is retained.".into());self.apply_policy();return;}
        let id = self.tabs[i].id; self.tabs[i].generation = self.next; self.next += 1; let generation = self.tabs[i].generation; let url = self.tabs[i].data.url.clone(); let r = self.rect(true);
        let p1 = self.proxy.clone(); let p2 = self.proxy.clone(); let p3 = self.proxy.clone();
        self.tabs[i].loading = true; self.tabs[i].error = None;
        let background=if self.disk.settings.easy.appearance=="light"{(245,246,250,255)}else{(16,17,22,255)};
        let builder = WebViewBuilder::new_with_web_context(&mut self.context).with_background_color(background);
        #[cfg(target_os = "windows")]
        let builder = builder.with_additional_browser_args("").with_browser_extensions_enabled(true);
        if let Some(extension_id)=extensions::page_id(&url){
            // The extension URL comes only from a reviewed installed manifest.
            // Never give this renderer the shell IPC API, focus scripts or internal scheme.
            if !self.extensions.iter().any(|e|e.id==extension_id&&e.enabled){
                self.tabs[i].loading=false;self.tabs[i].error=Some("This extension is not enabled. Open Extensions to manage it.".into());return;
            }
            let owner=extension_id.clone();
            let external=self.proxy.clone();
            let result=builder.with_url("about:blank").with_bounds(r).with_visible(false).with_focused(false)
                .with_navigation_handler(move |u|{
                    if u=="about:blank"||extensions::page_id(&u).as_deref()==Some(owner.as_str()){return true;}
                    if allowed(&u){let _=external.send_event(Event::Popup(id,generation,u));}
                    false
                })
                .with_document_title_changed_handler(move |title|{let _=p1.send_event(Event::Title(id,generation,title));})
                .with_on_page_load_handler(move |e,u|{let _=p2.send_event(Event::Loaded(id,generation,matches!(e,PageLoadEvent::Finished),u));})
                .with_new_window_req_handler(move |u,_|{if allowed(&u){let _=p3.send_event(Event::Popup(id,generation,u));}NewWindowResponse::Deny})
                .build_as_child(self.window.as_ref().unwrap());
            match result {
                Ok(v)=>{
                    let _=control::shortcuts(&v,self.proxy.clone(),id,generation);
                    if let Err(e)=v.load_url(&url){self.tabs[i].loading=false;self.tabs[i].error=Some(format!("Extension page could not open: {e}"));}
                    self.tabs[i].view=Some(v);self.tabs[i].visible=None;
                },
                Err(e)=>{self.tabs[i].loading=false;self.tabs[i].error=Some(format!("Extension interface unavailable: {e}"));}
            }
            return;
        }
        let init = format!("{PERF}\n{ADS_JS}\nwindow.__velocityAds && window.__velocityAds({},{},{},{},{},{});window.__velocityMotion && window.__velocityMotion({});", self.disk.settings.control.youtube_acceleration(), self.disk.settings.control.twitch_accel, self.disk.settings.control.twitch_ads, self.disk.settings.control.youtube_cosmetic(), self.disk.settings.control.youtube_skip, self.disk.settings.control.netflix_intro_skip, self.disk.settings.reduce_motion);
        let lite = youtube::PlayerRequest::default();
        let navigation = lite.clone();
        let focus_proxy=self.proxy.clone();
        let last_hint=std::sync::Mutex::new(None::<(Instant,String)>);
        let result = builder
            .with_initialization_script(init)
            .with_initialization_script(passwords::FOCUS_JS)
            .with_initialization_script(include_str!("../ui/picture-in-picture.js"))
            .with_initialization_script(include_str!("../ui/chatgpt-theme.js"))
            .with_initialization_script("(()=>{let selected='';document.addEventListener('pointerdown',()=>{selected='';},true);document.addEventListener('selectionchange',()=>{const s=String(getSelection()||'');if(s.trim())selected=s.slice(0,30000);});window.__velocitySelectedText=()=>String(getSelection()||'').trim()||selected;})();")
            .with_ipc_handler(move |request| {
                // Website IPC carries only a validated, non-secret focus hint.
                let Some(hint)=passwords::parse_focus(request.body()) else{return;};
                let source=request.uri().to_string();
                if source.len()>4096||passwords::https_origin(&source).is_none(){return;}
                if let Ok(mut last)=last_hint.lock(){
                    if last.as_ref().is_some_and(|(at,body)|at.elapsed()<Duration::from_millis(150)&&body==request.body()){return;}
                    *last=Some((Instant::now(),request.body().to_string()));
                    let _=focus_proxy.send_event(Event::LoginFocus(id,generation,source,hint));
                }
            })
            .with_url("about:blank").with_bounds(r).with_visible(false).with_focused(false)
            .with_navigation_handler(move |u| {
                navigation.start(&u);
                allowed(&u) || u == "about:blank"
            })
            .with_document_title_changed_handler(move |title| { let _ = p1.send_event(Event::Title(id,generation,title)); })
            .with_on_page_load_handler(move |e,u| { let _ = p2.send_event(Event::Loaded(id,generation, matches!(e,PageLoadEvent::Finished),u)); })
            .with_new_window_req_handler(move |u,_| { if allowed(&u) { let _ = p3.send_event(Event::Popup(id,generation,u)); } NewWindowResponse::Deny })
            .build_as_child(self.window.as_ref().unwrap());
        match result { Ok(v) => {if let Err(e)=passwords::configure(&v,self.disk.settings.password_autosave,self.disk.settings.general_autofill){startup_log(&self.dir,&format!("Autofill unavailable: {e}"));}if let Err(e)=control::install(&v,self.filter.clone(),lite){self.filter_errors+=1;startup_log(&self.dir,&format!("Request filter unavailable: {e}"));}let _=v.zoom(f64::from(self.tabs[i].zoom)/100.);let _=control::mute(&v,self.tabs[i].muted);let _=control::watch_zoom(&v,self.proxy.clone(),id,generation);if let Err(e)=control::watch_media(&v,self.proxy.clone(),id,generation){startup_log(&self.dir,&format!("Native media or favicon events unavailable: {e}"));}if let Err(e)=control::watch_downloads(&v,self.proxy.clone(),self.tabs[i].downloads.clone()){startup_log(&self.dir,&format!("Download handler unavailable: {e}"));}if let Err(e)=control::watch_navigation(&v,self.proxy.clone(),id,generation){startup_log(&self.dir,&format!("Native navigation events unavailable: {e}"));}let first=serde_json::to_string(&url).unwrap_or_default();if v.evaluate_script(&format!("location.replace({first});")).is_err(){let _=v.load_url(&url);}if let Err(e)=control::shortcuts(&v,self.proxy.clone(),id,generation){startup_log(&self.dir,&format!("Native shortcuts unavailable: {e}"));}if let Err(e)=control::watch_fullscreen(&v,self.proxy.clone(),id,generation){startup_log(&self.dir,&format!("Native fullscreen unavailable: {e}"));}self.tabs[i].view=Some(v);self.tabs[i].visible=None;}, Err(e) => { self.tabs[i].loading=false; self.tabs[i].error=Some(format!("Unable to start website renderer: {e}")); } }
    }
    fn refresh_mods(&mut self,force:bool){
        if self.mods_refreshing||self.mod_download.is_some()||(!force&&self.mods_last.is_some_and(|t|t.elapsed()<Duration::from_secs(300))){return;}
        self.mods_refreshing=true;self.mods_last=Some(Instant::now());self.mods_status="Checking for new VelMods…".into();
        let p=self.proxy.clone();let dir=self.dir.clone();
        std::thread::spawn(move||{let _=p.send_event(Event::ModsRefreshed(public_mods::refresh(&dir)));});
    }
    fn show(&mut self, focus: bool) {
        if self.panel=="mods"{self.refresh_mods(false);}
        self.close_extension_popup();
        self.expand_active_group();
        if self.site_fullscreen.is_some_and(|(id,generation,_)|id!=self.active||!self.panel.is_empty()||self.index(id).is_none_or(|i|self.tabs[i].generation!=generation||self.tabs[i].view.is_none())){self.leave_site_fullscreen();}
        let i = self.current();
        if self.panel.is_empty() { self.ensure(i); }
        let showing_shell=self.site_fullscreen.is_none()&&(!self.panel.is_empty()||self.tabs[i].view.is_none());
        // Restore the full opaque shell *before* hiding the previous website;
        // otherwise the uncovered parts of the parent may flash white.
        if showing_shell{
            if let Some(c)=&self.chrome{layer::resize_bounds(c,self.rect(false));}
            self.layer();
        }
        let c=&self.disk.settings.control;
        for t in &mut self.tabs {
            if self.detached.contains_key(&t.id){continue;}
            let Some(v)=&t.view else{continue;};
            let visible=t.id==self.active && self.panel.is_empty();
            if t.id==self.active {
                if t.sleeping || t.pending {control::resume(v);t.sleeping=false;}
                if t.low {control::low(v,false);t.low=false;}
            }
            // Avoid walking every background renderer through a redundant COM
            // visibility change on each tab switch. Retry after a failed call.
            let was_visible=t.visible==Some(true);
            if t.visible!=Some(visible) {
                t.visible=if v.set_visible(visible).is_ok(){Some(visible)}else{None};
            }
            // Reclaim eligible background working sets as soon as a tab leaves
            // the foreground, instead of waiting for the five-second sampler.
            // This is only a memory hint; the guarded sleep/discard path is unchanged.
            if was_visible && t.visible==Some(false) && t.id!=self.active
                && !t.data.pinned && !t.loading && !t.sleeping && !t.pending && !t.low
                && t.downloads.get()==0 && !t.audio && !recently_audible(t.last_audio)
                && !control::protected_site(&t.data.url) && c.low(t.last_active.elapsed(),false)
                && (t.muted || control::quiet(v)) {
                control::low(v,true);t.low=true;
            }
            // Navigation and settings changes repair the controller. On re-show,
            // only refresh preferences, without recompiling the ad script.
            if visible && !was_visible && allowed(&t.data.url) {
                let _=v.evaluate_script(&media_settings(&self.disk.settings));
            }
            if visible && focus {let _=v.focus();}
        }
        if focus && (!self.panel.is_empty() || self.tabs[i].view.is_none()) { if let Some(c) = &self.chrome { let _ = c.focus(); } }
        if !showing_shell{self.layer();}
        self.sync();
    }
    fn select(&mut self,id:u64) { if id!=self.active && !self.detached.contains_key(&id){self.leave_site_fullscreen();} if let Some(d)=self.detached.get(&id){d.window.focus_window();return;} if self.index(id).is_some() { self.set_main_menu(false);self.set_omnibox(false);self.overlay.clear(); if id!=self.active {let old=self.current();self.tabs[old].last_active=Instant::now();self.active=id;}let i=self.current();self.tabs[i].last_active=Instant::now();self.tabs[i].last_probe=None; self.panel=base_panel(&self.tabs[self.current()].data.url); self.show(false); } }
    fn new_tab(&mut self, url: String) {
        if matches!(url.as_str(), CAD_URL | MODS_URL) {
            if let Some(id) = self.tabs.iter().find(|t| t.data.url == url).map(|t| t.id) {
                self.select(id);
                return;
            }
        }
        if self.tabs.len() >= TAB_LIMIT { self.notice="Tab safety limit reached (4096).".into();self.sync();return; } let mut d=SavedTab::home(); if url != HOME { d.title=match url.as_str(){CAD_URL=>"Velocity CAD".into(),MODS_URL=>"VelMods".into(),SETTINGS_URL=>"Settings".into(),SETUP_URL=>"Welcome to Velocity".into(),_=>url.clone()}; d.url=url; } let id=self.insert(d); if self.tabs.iter().filter(|t|t.view.is_some()).count()>=LIVE_LIMIT.saturating_sub(2)&&!internal(&self.tabs[self.index(id).unwrap()].data.url){self.notice="New tab queued in background to protect memory.".into();self.apply_policy();}else{self.select(id);} }
    fn empty_new_tab(&self,t:&Tab)->bool{
        disposable_new_tab(t,self.detached.contains_key(&t.id),t.id==self.active&&!self.panel.is_empty())
    }
    fn close_new_tabs(&mut self,keep_active:bool){
        let mut ids:std::collections::HashSet<u64>=self.tabs.iter().filter(|t|self.empty_new_tab(t)&&!(keep_active&&t.id==self.active)).map(|t|t.id).collect();
        // Leave one usable main-window tab when every tab is an empty start page.
        if self.tabs.iter().all(|t|self.detached.contains_key(&t.id)||ids.contains(&t.id)){
            ids.remove(&self.active);
        }
        if ids.is_empty(){return;}
        let switch=ids.contains(&self.active);
        let next=if switch{
            let i=self.current();
            self.tabs.iter().skip(i+1).chain(self.tabs[..i].iter().rev()).find(|t|!ids.contains(&t.id)&&!self.detached.contains_key(&t.id)).map(|t|t.id)
        }else{None};
        // Batch removal: do not fill the recently closed list with disposable pages,
        // activate intermediate tabs, or recreate any surviving native renderer.
        self.tabs.retain(|t|!ids.contains(&t.id));
        if let Some(id)=next{
            self.active=id;
            let i=self.current();self.tabs[i].last_active=Instant::now();self.tabs[i].last_probe=None;
            self.panel=base_panel(&self.tabs[i].data.url);self.show(false);
        }
    }
    fn close(&mut self,id:u64) { if self.site_fullscreen.is_some_and(|(a,_,_)|a==id){self.leave_site_fullscreen();} if let Some(i)=self.index(id) { if self.tabs[i].downloads.get()>0{self.notice="Wait for this tab’s download to finish before closing it.".into();self.sync();return;}let t=self.tabs.remove(i); self.closed.push_front(t.data.clone()); self.closed.truncate(30); drop(t); self.detached.remove(&id); if !self.tabs.iter().any(|t|!self.detached.contains_key(&t.id)) { self.active=self.insert(SavedTab::home()); } else if id==self.active { self.active=self.tabs.iter().skip(i).chain(self.tabs.iter().take(i)).find(|t|!self.detached.contains_key(&t.id)).unwrap().id;let a=self.current();self.tabs[a].last_active=Instant::now(); } self.panel=base_panel(&self.tabs[self.current()].data.url); self.show(false); } }
    fn open_settings(&mut self) {
        if let Some(id)=self.tabs.iter().find(|t| t.data.url==SETTINGS_URL).map(|t|t.id) { self.select(id); } else { self.new_tab(SETTINGS_URL.into()); }
    }
    // Profile discovery is local I/O and must never block the window or startup.
    fn scan_profiles(&mut self,notify:bool){
        self.profiles_refresh_notice|=notify;
        if self.profiles_busy{return;}
        self.profiles_busy=true;
        let p=self.proxy.clone();
        std::thread::spawn(move||{let _=p.send_event(Event::ProfilesDetected(browser_import::detect_profiles()));});
    }
    fn open_setup(&mut self){
        self.scan_profiles(false);
        if let Some(id)=self.tabs.iter().find(|t|t.data.url==SETUP_URL).map(|t|t.id){self.select(id);}else{self.new_tab(SETUP_URL.into());}
    }
    fn finish_setup(&mut self){
        self.disk.setup_completed=Some(true);
        if self.tabs[self.current()].data.url==SETUP_URL{
            let i=self.current();let id=self.tabs[i].id;
            // Keep the tab count and never discard another page.
            let group=self.tabs[i].data.group.clone();let pin=self.tabs[i].data.pinned;self.tabs[i]=Tab::new(id,SavedTab::home());self.tabs[i].data.group=group;self.tabs[i].data.pinned=pin;
            self.panel.clear();self.show(false);
        }
    }
    fn navigate(&mut self, text:&str) {
        self.close_extension_popup();
        self.leave_site_fullscreen();
        if matches!(text.trim(),CAD_URL|MODS_URL) { self.new_tab(text.trim().into()); return; }
        if text.trim() == "velocity://onshape" {
            // Use an ordinary website tab, never a frame in the privileged browser UI.
            let existing = self.tabs.iter().find(|tab|
                web_origin(&tab.data.url).as_deref() == Some("https://cad.onshape.com")
            ).map(|t| t.id);
            if let Some(id) = existing { self.select(id); }
            else { self.new_tab(ONSHAPE_URL.into()); }
            return;
        }
        if text.trim()==SETUP_URL {self.open_setup();return;}
        if text.trim()==SETTINGS_URL {self.open_settings();return;}
        if text.trim()=="velocity://extensions" {self.open_extension_menu();return;}
        let Some(u)=target(text,&self.disk.settings.search) else {return;}; let i=self.current(); self.panel.clear();
        if extensions::page_id(&self.tabs[i].data.url).is_some(){self.new_tab(u);return;}
        if u==HOME { if self.tabs[i].downloads.get()>0{self.new_tab(HOME.into());return;}let pin=self.tabs[i].data.pinned;let group=self.tabs[i].data.group.clone(); let id=self.tabs[i].id; self.tabs[i]=Tab::new(id,SavedTab::home()); self.tabs[i].data.pinned=pin;self.tabs[i].data.group=group; self.show(false); return; }
        if web_origin(&u)!=self.tabs[i].favicon_origin{self.tabs[i].favicon=None;self.tabs[i].favicon_origin=None;} self.tabs[i].zoom=web_origin(&u).and_then(|o|self.disk.zoom_sites.get(&o).copied()).unwrap_or(100);self.tabs[i].data.url=u.clone(); self.tabs[i].data.title=u.clone(); self.tabs[i].error=None;
        self.tabs[i].loading=true;if let Some(v)=&self.tabs[i].view { let _=v.load_url(&u); } else { self.ensure(i); }
        self.show(true);
    }
    fn set_motion(&mut self,on:bool) {self.disk.settings.reduce_motion=on;for t in &self.tabs {if allowed(&t.data.url)&&!t.sleeping && !t.pending {if let Some(v)=&t.view {let _=v.evaluate_script(&media_controls(&self.disk.settings,&t.data.url));}}}}
    fn apply_policy(&mut self) {
        let mut changed=false;
        let c=&self.disk.settings.control;
        let capacity=self.tabs.iter().filter(|t|t.view.is_some()).count()>=LIVE_LIMIT.saturating_sub(2);
        let pressure=capacity || (self.usage.available && c.memory_mb>0 && self.usage.memory_mb>u64::from(c.memory_mb));
        for t in &mut self.tabs {
            if self.detached.contains_key(&t.id)||t.downloads.get()>0{continue;}
            let Some(v)=&t.view else{continue};
            // Never reduce memory, suspend or discard audible tabs, even under pressure.
            // Native audio detection is conservative when unavailable and retains a grace period.
            let quiet=t.muted||control::quiet(v);
            if !quiet {t.last_audio=Some(Instant::now());}
            let audible=!quiet;
            if t.audio!=audible{t.audio=audible;changed=true;}
            if !t.muted && (audible || recently_audible(t.last_audio)) {
                if t.sleeping||t.pending{control::resume(v);changed|=t.sleeping;t.sleeping=false;}
                if t.low{control::low(v,false);t.low=false;}
                continue;
            }
            let youtube = c.youtube_saver && t.id!=self.active && !t.data.pinned && !t.loading && control::youtube_video_site(&t.data.url);
            if youtube {
                if t.sleeping || t.pending {control::resume(v);t.sleeping=false;continue;}
                let idle=t.last_active.elapsed();
                let low=quiet && c.low(idle,pressure);
                if low!=t.low{control::low(v,low);t.low=low;}
                if c.youtube_due(idle,pressure) && quiet && t.last_probe.is_none_or(|x|x.elapsed()>=Duration::from_secs(5)) {
                    if let Ok(url)=v.url(){if control::youtube_video_site(&url){
                        t.last_probe=Some(Instant::now());let p=self.proxy.clone();let id=t.id;let gen=t.generation;let epoch=t.navigation_epoch;
                        let _=v.evaluate_script_with_callback(youtube::IDLE,move |s|{
                            if let Some(seconds)=youtube::seconds(&s) {
                                let _=p.send_event(Event::YouTubeProbe(id,gen,epoch,url.clone(),seconds));
                            }
                        });
                    }}
                }
                continue;
            }
            let eligible=t.id!=self.active && !t.data.pinned && !t.loading && !control::protected_site(&t.data.url);
            if !eligible || c.sleep_minutes==0 {if t.sleeping || t.pending {control::resume(v);changed|=t.sleeping;t.sleeping=false;}}
            let idle=t.last_active.elapsed();
            if t.sleeping && eligible && c.discard_due(idle,pressure)
                && control::discard_retry_due(t.last_probe.map(|p|p.elapsed())) {
                // A sleeping renderer is not worth waking repeatedly to run
                // the same discard probe. Keep the existing timestamp.
                control::resume(v);t.sleeping=false;changed=true;
            }
            if t.sleeping || t.pending {continue;}
            let quiet=eligible && quiet;
            let low=quiet && c.low(idle,pressure);
            if low!=t.low{control::low(v,low);t.low=low;}
            if quiet && (c.due(idle) || c.discard_due(idle,pressure)) && t.last_probe.is_none_or(|x|x.elapsed()>=Duration::from_secs(15)) {
                if let Ok(url)=v.url(){
                    t.last_probe=Some(Instant::now());let p=self.proxy.clone();let id=t.id;let gen=t.generation;let epoch=t.navigation_epoch;
                    let _=v.evaluate_script_with_callback("Boolean(document.hidden && window.__velocityCanSleep && window.__velocityCanSleep())",move |s|{let _=p.send_event(Event::SleepProbe(id,gen,epoch,url.clone(),false,s.trim()=="true"));});
                }
            }
        }
        if changed {self.sync();}
    }
    fn switch_youtube(&self) {
        if !self.panel.is_empty() { return; }
        let t = &self.tabs[self.current()];
        if t.loading || self.detached.contains_key(&t.id) { return; }
        let Some(v) = &t.view else { return; };
        let Ok(url) = v.url() else { return; };
        if youtube::mode(&url).is_empty() || t.data.url != url { return; }
        let (id, generation, epoch) = (t.id, t.generation, t.navigation_epoch);
        let p = self.proxy.clone();
        let fallback = url.clone();
        if v.evaluate_script_with_callback(youtube::MANUAL, move |s| {
            let _ = p.send_event(Event::YouTubeSwitch(id,generation,epoch,url.clone(),youtube::seconds(&s)));
        }).is_err() {
            let _ = self.proxy.send_event(Event::YouTubeSwitch(id,generation,epoch,fallback,None));
        }
    }
    fn finish_youtube_switch(&mut self,id:u64,generation:u64,epoch:u64,url:String,position:Option<u32>) {
        if id != self.active || !self.panel.is_empty() || self.detached.contains_key(&id) { return; }
        let Some(i) = self.index(id) else { return; };
        let t = &mut self.tabs[i];
        if t.generation != generation || t.navigation_epoch != epoch || t.loading || t.data.url != url
            || t.view.as_ref().and_then(|v| v.url().ok()).as_deref() != Some(url.as_str()) { return; }
        let Some(next) = youtube::switch(&url,t.youtube_watch.as_deref(),position) else { return; };
        t.youtube_watch = (youtube::mode(&url) == "watch").then_some(url);
        self.navigate(&next);
        self.schedule_session_save();
    }
    fn finish_youtube_probe(&mut self,id:u64,generation:u64,epoch:u64,url:String,seconds:u32) {
        if id==self.active||self.detached.contains_key(&id){return;}
        let Some(i)=self.index(id) else{return;};let c=&self.disk.settings.control;
        let pressure=self.tabs.iter().filter(|t|t.view.is_some()).count()>=LIVE_LIMIT.saturating_sub(2) || (self.usage.available && c.memory_mb>0 && self.usage.memory_mb>u64::from(c.memory_mb));
        let t=&mut self.tabs[i];
        if t.downloads.get()>0 || t.generation!=generation || t.navigation_epoch!=epoch || t.pending || t.sleeping || t.data.pinned || t.loading || t.audio || recently_audible(t.last_audio) || !c.youtube_due(t.last_active.elapsed(),pressure){return;}
        let Some(v)=&t.view else{return;};
        if !control::youtube_video_site(&url) || v.url().ok().as_deref()!=Some(url.as_str()) || !control::quiet(v){return;}
        // Retain the current video position without keeping a website renderer alive.
        t.data.url=youtube::resume(&url,seconds);t.view.take();t.generation=0;t.loading=false;t.back=false;t.forward=false;t.sleeping=false;t.pending=false;t.low=false;t.last_probe=None;
        self.save();self.sync();
    }
    fn finish_probe(&mut self,id:u64,generation:u64,epoch:u64,expected_url:String,manual:bool,safe:bool) {
        if !safe || id==self.active||self.detached.contains_key(&id){return;}let Some(i)=self.index(id) else{return};let live=self.tabs.iter().filter(|t|t.view.is_some()).count();let t=&mut self.tabs[i];
        let c=&self.disk.settings.control;
        let pressure=live>=LIVE_LIMIT.saturating_sub(2)||(self.usage.available && c.memory_mb>0 && self.usage.memory_mb>u64::from(c.memory_mb));
        let idle=t.last_active.elapsed();
        if t.downloads.get()>0 || t.view.is_none() || t.generation!=generation || t.navigation_epoch!=epoch || t.pending || t.sleeping || t.data.pinned || t.loading || t.audio || recently_audible(t.last_audio) || control::protected_site(&t.data.url) || (!manual&&!(c.due(idle)||c.discard_due(idle,pressure))){return;}
        if let Some(v)=&t.view {if (t.muted||control::quiet(v))&&v.url().ok().as_deref()==Some(expected_url.as_str()){
            if manual||c.discard_due(idle,pressure) {
                let Ok(url)=v.url() else{return;};
                if !allowed(&url) || control::protected_site(&url){return;}
                t.data.url=url;t.view.take();t.generation=0;t.loading=false;t.back=false;t.forward=false;t.sleeping=false;t.pending=false;t.low=false;t.last_probe=None;
                self.save();self.sync();
            } else {if t.low{control::low(v,false);t.low=false;}t.pending=control::suspend(v,self.proxy.clone(),id,generation);}
        }}
    }
    // Keep the current website visible. Only the trusted shell draws this flyout.
    fn open_extension_menu(&mut self){
        self.close_extension_popup();
        self.set_main_menu(false);self.set_omnibox(false);
        if self.site_fullscreen.is_some(){self.leave_site_fullscreen();}
        if let Some(c)=&self.chrome{let _=c.focus();let _=c.evaluate_script("window.velocityOpenExtensions && window.velocityOpenExtensions();");}
    }
    fn download_extension(&mut self,text:&str,offered:Option<String>){
        if self.extension_busy||self.extension_pending.is_some(){return;}
        self.extension_pending=None;self.extension_busy=true;self.extension_activity="downloading";
        self.extension_status="Downloading and checking package signature…".into();
        let dir=self.dir.clone();let p=self.proxy.clone();let text=text.to_owned();
        let version=self.tabs.iter().find_map(|t|t.view.as_ref().and_then(extensions::runtime_version)).or_else(extensions::available_runtime_version);
        std::thread::spawn(move||{
            let result=if let Some(uri)=offered.as_deref(){
                store::download_from_store(&text,&dir,version.as_deref(),Some(uri))
            }else{store::download(&text,&dir,version.as_deref())};
            let _=p.send_event(Event::PackageReady(result));
        });
        self.sync();
    }
    fn install_bundled_web_themes(&mut self)->bool{
        #[cfg(windows)] {
            if self.disk.bundled_web_themes_id.is_none()&&!self.extension_busy&&self.extension_pending.is_none(){
                match bundled_extensions::prepare(&self.dir){
                    Ok(m)=>{self.extension_activity="installing";self.extension_status="Adding built-in Velocity Web Themes…".into();self.extension_run(extensions::Operation::Install(m));return self.extension_busy;},
                    Err(e)=>{self.extension_activity="error";self.extension_status=format!("Built-in Web Themes could not be installed: {e}");}
                }
            }
        }
        false
    }
    // Web Themes is shipped but opt-in. Apply this once to a pre-existing bundled
    // installation too; do not touch third-party extensions or erase stored preferences.
    fn default_web_themes_off(&mut self)->bool{
        if self.disk.bundled_web_themes_opt_in_ready||self.extension_busy||self.extension_pending.is_some()||self.extension_activity=="web-themes-pause-failed"{return false;}
        let Some(id)=self.disk.bundled_web_themes_id.clone() else{return false};
        let Some(row)=self.extensions.iter().find(|e|e.id==id) else{
            // Respect an explicit uninstall rather than reinstalling.
            self.disk.bundled_web_themes_opt_in_ready=true;self.save();return false;
        };
        if !row.enabled{
            self.disk.bundled_web_themes_opt_in_ready=true;
            if matches!(self.extension_activity,"pausing-web-themes"|"installed"){self.extension_activity="";self.extension_status="Velocity Web Themes is off by default. Enable it in Extensions when you want to style websites.".into();}
            self.save();return false;
        }
        // Only the exact verified built-in package can be changed automatically.
        if self.extension_activity=="pausing-web-themes"{self.extension_activity="web-themes-pause-failed";self.extension_status="Could not confirm Web Themes was disabled. Disable it in Extensions.".into();return false;}
        if !self.disk.extension_manifests.get(&id).is_some_and(|m|bundled_extensions::is_bundled(&self.dir,m)){return false;}
        self.extension_activity="pausing-web-themes";
        self.extension_status="Keeping built-in web themes off until you enable them…".into();
        self.extension_run(extensions::Operation::Enable(id,false));
        if !self.extension_busy{self.extension_activity="web-themes-pause-failed";}
        self.extension_busy
    }
    fn extension_run(&mut self,op:extensions::Operation){
        if self.extension_busy{return;}
        #[cfg(windows)] {
            if self.extension_host.is_none() {
                let Some(w)=self.window.as_ref() else{return};
                let result=WebViewBuilder::new_with_web_context(&mut self.context).with_additional_browser_args("").with_browser_extensions_enabled(true).with_url("about:blank").with_visible(false).with_focused(false).with_navigation_handler(|u|u=="about:blank").with_new_window_req_handler(|_,_|NewWindowResponse::Deny).build_as_child(w);
                match result{Ok(v)=>self.extension_host=Some(v),Err(e)=>{if !self.tabs.iter().any(|t|t.view.is_some()){self.extension_status=format!("Could not initialise the extension profile: {e}");self.sync();return;}}}
            }
            if let Some(v)=self.extension_host.as_ref().or_else(||self.tabs.iter().find_map(|t|t.view.as_ref())){
                self.extension_busy=true;
                if let Err(e)=extensions::run(v,op,self.proxy.clone()){self.extension_status=e;self.extension_busy=false;self.extension_host.take();}
            }
        }
        #[cfg(not(windows))] {let _=op;self.extension_status="Native extensions require Windows.".into();}
        self.sync();
    }
    fn extension_bounds(&self,anchor:f64,desired:[u32;2])->Rect{
        let w=self.window.as_ref().unwrap();let size=w.inner_size();
        let r=layer::extension_rect(size.width as i32,size.height as i32,w.scale_factor(),self.frame_top(),anchor,desired);
        Rect{position:PhysicalPosition::new(r.left,r.top).into(),size:PhysicalSize::new((r.right-r.left) as u32,(r.bottom-r.top) as u32).into()}
    }
    fn close_extension_popup(&mut self){
        if let Some(p)=self.extension_popup.take(){let _=p.view.set_visible(false);drop(p);self.layer();self.sync();}
    }
    fn open_extension(&mut self,id:&str,options:bool,anchor:Option<f64>){
        if self.extension_busy{return;}
        if !options&&self.extension_popup.as_ref().is_some_and(|p|p.id==id){self.close_extension_popup();return;}
        self.close_extension_popup();
        let Some(info)=self.extensions.iter().find(|e|e.id==id&&e.enabled) else{
            self.extension_status="Enable this extension first.".into();self.sync();return;
        };
        let name=info.name.clone();
        let declared=self.disk.extension_manifests.get(id).and_then(|m|{
            let current=extensions::inspect(&m.path).ok()?;
            if current.version!=m.version||current.permissions!=m.permissions{return None;}
            let popup=!options&&current.popup.is_some();
            let mut url=extensions::page_url(id,&current,options)?;
            if popup&&self.disk.bundled_web_themes_id.as_deref()==Some(id)&&bundled_extensions::is_bundled(&self.dir,&current){
                if let Ok(mut u)=Url::parse(&url){
                    let active=&self.tabs[self.current()].data.url;
                    if let Some(host)=Url::parse(active).ok().filter(|v|matches!(v.scheme(),"http"|"https")).and_then(|v|v.host_str().map(str::to_owned)){
                        u.query_pairs_mut().append_pair("velocityHost",&host);
                    }
                    url=u.to_string();
                }
            }
            Some((url,popup))
        });
        let Some((url,popup))=declared else{
            self.extension_status=format!("{name} has no compatible declared page. Background and content-script extensions can work without an interface.");self.sync();self.open_extension_menu();return;
        };
        // Options are full pages. Only the declared action popup is compact.
        if !popup{
            if let Some(id)=self.tabs.iter().find(|t|t.data.url==url).map(|t|t.id){self.select(id);}
            else{self.new_tab(url);}
            self.save();self.sync();return;
        }
        if self.site_fullscreen.is_some(){self.leave_site_fullscreen();}
        let anchor=anchor.filter(|x|x.is_finite()).unwrap_or(52.).clamp(8.,10000.);
        let size=[420,260];let bounds=self.extension_bounds(anchor,size);
        let Some(window)=self.window.as_ref() else{return;};
        let token=self.next;self.next+=1;
        let owner=id.to_owned();let external=self.proxy.clone();let new_link=self.proxy.clone();
        let builder=WebViewBuilder::new_with_web_context(&mut self.context);
        #[cfg(windows)]
        let builder=builder.with_additional_browser_args("").with_browser_extensions_enabled(true);
        let built=builder.with_url("about:blank").with_bounds(bounds).with_visible(false).with_focused(false)
            .with_navigation_handler(move |u|{
                if u=="about:blank" || extensions::page_id(&u).as_deref()==Some(owner.as_str()){return true;}
                if allowed(&u){let _=external.send_event(Event::ExtensionPopupLink(token,u));}
                false
            })
            .with_new_window_req_handler(move |u,_|{if allowed(&u){let _=new_link.send_event(Event::ExtensionPopupLink(token,u));}NewWindowResponse::Deny})
            .build_as_child(window);
        let result=built.map_err(|e|e.to_string()).and_then(|view|{
            extensions::popup_events(&view,self.proxy.clone(),token).map_err(|e|e.to_string())?;
            view.load_url(&url).map_err(|e|e.to_string())?;Ok(view)
        });
        match result{
            Ok(view)=>{
                let running=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
                self.extension_popup=Some(ExtensionPopup{view,id:id.into(),token,anchor,size,probing:false,running:running.clone()});
                if let Some(p)=&self.extension_popup{let _=p.view.set_visible(true);}
                self.layer();if let Some(p)=&self.extension_popup{let _=p.view.focus();}
                let proxy=self.proxy.clone();std::thread::spawn(move||{
                    while running.load(std::sync::atomic::Ordering::Acquire){
                        std::thread::sleep(Duration::from_millis(350));
                        if !running.load(std::sync::atomic::Ordering::Acquire)||proxy.send_event(Event::ExtensionPopupProbe(token)).is_err(){break;}
                    }
                });
                self.sync();
            }
            Err(e)=>{self.extension_status=format!("Could not open {name} popup: {e}");self.sync();self.open_extension_menu();}
        }
    }
    fn probe_extension_popup(&mut self,token:u64){
        let Some(p)=self.extension_popup.as_mut().filter(|p|p.token==token&&!p.probing) else{return;};
        if p.view.url().ok().and_then(|u|extensions::page_id(&u)).as_deref()!=Some(p.id.as_str()){return;}
        let proxy=self.proxy.clone();
        // Measure from the extension's own DOM, not IPC. Values are untrusted
        // and clamped to the browser viewport when applied.
        let js="(()=>{const b=document.body;if(!b)return [0,0];const r=b.getBoundingClientRect();return [Math.ceil(Math.max(r.width,b.scrollWidth)),Math.ceil(Math.max(r.height,b.scrollHeight))];})()";
        p.probing=p.view.evaluate_script_with_callback(js,move |raw|{
            let size=serde_json::from_str::<[f64;2]>(&raw).unwrap_or([0.,0.]);
            let _=proxy.send_event(Event::ExtensionPopupMeasured(token,size));
        }).is_ok();
    }
    fn configure_passwords(&mut self){
        if let Some(d)=&self.spotify {
            if let Err(e)=passwords::configure(&d.view,self.disk.settings.password_autosave,self.disk.settings.general_autofill){
                self.notice=format!("Spotify autofill unavailable: {e}");
            }
        }
        for t in &self.tabs{if let Some(v)=&t.view{if let Err(e)=passwords::configure(v,self.disk.settings.password_autosave,self.disk.settings.general_autofill){self.notice=format!("Autofill unavailable: {e}");}}}}
    fn check_updates(&mut self) {
        if self.update_busy {return;} self.update_last=Some(Instant::now());
        if updates::store_managed(){
            let result=self.window.as_ref().ok_or_else(||"Browser window is not ready.".to_string()).and_then(|w|self.store_update.check(w));
            self.update_busy=result.is_ok();
            self.update_status=match result{Ok(())=>"Checking Microsoft Store for updates…".into(),Err(e)=>format!("Could not check Microsoft Store: {e}")};
            self.sync();return;
        }
        if updates::repo().is_none(){self.update_status="No release channel configured for this local build.".into();self.sync();return;}
        self.update_busy=true;self.update_status="Checking for updates…".into();self.sync();let p=self.proxy.clone();
        std::thread::spawn(move||{let _=p.send_event(Event::UpdateChecked(updates::check()));});
    }
    fn install_store_update(&mut self) {
        if self.update_busy || !self.store_update.available(){return;}
        if !self.save_checked(){self.update_status="Update deferred: could not save browser data.".into();self.sync();return;}
        let result=self.store_update.install();
        self.update_busy=result.is_ok();
        self.update_status=match result{Ok(())=>"Microsoft Store is handling the update. Velocity may close to finish installation.".into(),Err(e)=>format!("Could not start Store update: {e}")};
        self.sync();
    }
    fn poll_store_update(&mut self){
        use store_updates::{Completion,InstallOutcome};
        if let Some(result)=self.store_update.poll(){
            self.update_busy=false;
            self.update_status=match result{
                Completion::Checked(Ok(true))=>"An update is available from Microsoft Store.".into(),
                Completion::Checked(Ok(false))=>"You are up to date.".into(),
                Completion::Checked(Err(e))=>format!("Could not check Microsoft Store: {e}"),
                Completion::Installed(Ok(InstallOutcome::Completed))=>"Microsoft Store completed the update. Reopen Velocity if needed.".into(),
                Completion::Installed(Ok(InstallOutcome::Canceled))=>"Update canceled. You can try again when convenient.".into(),
                Completion::Installed(Ok(InstallOutcome::Deferred(state)))=>format!("Microsoft Store returned {state}. Check again or retry later."),
                Completion::Installed(Err(e))=>format!("Store update failed: {e}"),
            };
            self.sync();
        }
    }
    fn stage_update(&mut self) {
        if updates::store_managed() || !updates::signed_updates_configured() || self.update_busy || self.update_staged.is_some(){return;}
        if let Some(r)=self.update_release.clone(){self.update_busy=true;self.update_status="Downloading verified update in the background…".into();self.sync();let p=self.proxy.clone();let dir=self.dir.clone();
            std::thread::spawn(move||{let _=p.send_event(Event::UpdateDownloaded(updates::stage(&r,&dir)));});
        }
    }
    fn vault_result(&self,message:&str){
        if let Some(c)=&self.chrome{if let Ok(s)=serde_json::to_string(message){let _=c.evaluate_script(&format!("window.velocityVaultResult && window.velocityVaultResult({s});"));}}
    }
    fn vault_fill(&self,tab:u64,id:&str,origin:&str,field:&str)->Result<(),String>{
        if !self.panel.is_empty()||tab!=self.active{return Err("Select the website tab first.".into());}
        let t=&self.tabs[self.current()];
        if t.loading||t.error.is_some(){return Err("Wait for the website to finish loading.".into());}
        let v=t.view.as_ref().ok_or("The website is not loaded.")?;
        let url=v.url().map_err(|_|"Cannot verify the current website.")?;
        if passwords::https_origin(&url).as_deref()!=Some(origin){return Err("The website has changed. Reopen saved logins.".into());}
        let login=self.disk.logins.iter().find(|l|l.id==id&&l.site==origin).ok_or("No matching saved login.")?;
        let script=passwords::fill_script(login,&url,field)?;
        let p=self.proxy.clone();let generation=t.generation;
        v.evaluate_script_with_callback(&script,move |result|{let _=p.send_event(Event::VaultFilled(tab,generation,result.trim()=="true"));}).map_err(|_|"Could not fill the selected field.".into())
    }
    fn action(&mut self, cmd:Command) {
        // The handshake can arrive from both script startup and page-load completion.
        // Paint the shell first; only initialise once, without a synchronous profile save.
        match &cmd {
            Command::Ready=>{
                if self.ready{return;}
                self.ready=true;
                startup_log(&self.dir,"Interface ready; bridge connected");
                if let Some(w)=&self.window{w.set_title(concat!("Velocity Browser v",env!("VELOCITY_PUBLIC_VERSION")));}
                if matches!(self.panel.as_str(),"setup"|"settings"){self.scan_profiles(false);}
                if self.panel.is_empty()&&!internal(&self.tabs[self.current()].data.url){self.sync();}
                else{self.show(false);}
                return;
            },
            Command::Presented=>{
                if !self.ready||self.presented{return;}
                self.presented=true;
                if let Some(w)=&self.window{w.set_visible(true);}
                self.resize();self.refresh_viewport_later();
                if let Some(c)=&self.chrome{let _=c.focus();}
                self.sync_wallpaper_focus();
                startup_log(&self.dir,"Initial interface rendered; window shown");
                let p=self.proxy.clone();let id=self.active;
                std::thread::spawn(move||{
                    // Give the shell one frame before constructing a restored website renderer.
                    std::thread::sleep(Duration::from_millis(16));let _=p.send_event(Event::StartupPage(id));
                    std::thread::sleep(Duration::from_millis(1500));let _=p.send_event(Event::StartupMaintenance);
                });
                return;
            },
            Command::WindowMinimize=>{if let Some(w)=&self.window{if custom_frame(w){w.set_minimized(true);}}return;},
            Command::WindowMaximize=>{if let Some(w)=&self.window{if custom_frame(w){if w.fullscreen().is_some(){if self.site_fullscreen.is_none(){exit_borderless(w,&mut self.fullscreen_restore);}}else{w.set_maximized(!w.is_maximized());}}}self.resize();self.refresh_viewport_later();return;},
            Command::WindowDrag=>{if let Some(w)=&self.window{if custom_frame(w)&&w.fullscreen().is_none(){let _=w.drag_window();}}return;},
            Command::WindowResize{edge}=>{if let Some(w)=&self.window{if frame_resizable(w){if let Some(direction)=frame_direction(edge){let _=w.drag_resize_window(direction);}}}return;},
            Command::WindowClose=>return,
            Command::DetectProfiles=>{if matches!(self.panel.as_str(),"settings"|"setup"){self.scan_profiles(true);self.sync();}return;},
            Command::MakeDefaultBrowser=>{if self.panel=="settings"{self.notice=match default_browser::register_and_open(){Ok(())=>"Select Velocity Browser in Windows Default apps and confirm your choice. If it does not open directly, search for Velocity Browser there.".into(),Err(e)=>e};self.sync();}return;},
            Command::OpenDefaultApps=>{if self.panel=="settings"{self.notice=match default_browser::open_default_apps(){Ok(())=>"Search for Velocity Browser in Windows Default apps and select it for HTTP and HTTPS.".into(),Err(e)=>e};self.sync();}return;},
            Command::RefreshDefaultBrowser=>{if self.panel=="settings"{self.sync();}return;},
            Command::VaultFill{tab,id,origin,field}=>{if let Err(e)=self.vault_fill(*tab,id,origin,field){self.vault_result(&e);}return;},
            Command::HistoryPage{page,query}=>{if self.panel=="history"{self.history_page=(*page).min(self.disk.history.len()/100);self.history_query=query.chars().take(200).collect();self.sync();}return;},
            Command::UpdateCheck=>{if self.update_last.is_some_and(|t|t.elapsed()<Duration::from_secs(10)){return;}self.check_updates();return;},
            Command::UpdateDownload=>{self.stage_update();return;},
            Command::UpdatePreference{enabled}=>{self.disk.settings.auto_updates=*enabled;self.save();self.sync();if *enabled{self.stage_update();}return;},
            Command::UpdateInstall=>return,
            Command::ExtensionDownload{text}=>{self.download_extension(text,None);return;},
            Command::ExtensionCrx=>{if !self.extension_busy&&self.extension_pending.is_none(){if let Some(path)=store::choose(){self.extension_activity="downloading";self.extension_busy=true;self.extension_status="Checking package signature…".into();let dir=self.dir.clone();let p=self.proxy.clone();std::thread::spawn(move||{let _=p.send_event(Event::PackageReady(store::local(&path,&dir)));});self.sync();self.open_extension_menu();}}return;},
            Command::ExtensionRefresh=>{if self.extension_pending.is_none(){self.extension_run(extensions::Operation::List);}return;},
            Command::ExtensionChoose=>{if !self.extension_busy&&self.extension_pending.is_none(){if let Some(path)=extensions::choose(){match extensions::inspect(&path){Ok(m)=>{self.extension_pending=Some(m);self.extension_activity="review";self.extension_status=String::new();},Err(e)=>{self.extension_activity="error";self.extension_status=e}}self.sync();self.open_extension_menu();}}return;},
            Command::ExtensionCancel=>{if !self.extension_busy{self.extension_pending=None;self.extension_activity="";self.extension_status.clear();self.sync();}return;},
            Command::ExtensionInstall=>{if !self.extension_busy{if let Some(m)=self.extension_pending.take(){
                match extensions::inspect(&m.path){Ok(current) if current==m=>{self.extension_activity="installing";self.extension_status="Installing…".into();self.extension_run(extensions::Operation::Install(m));if !self.extension_busy{self.extension_activity="error";self.sync();}},Ok(current)=>{self.extension_pending=Some(current);self.extension_activity="review";self.extension_status="Manifest changed. Review the updated permissions before installing.".into();self.sync();},Err(e)=>{self.extension_activity="error";self.extension_status=e;self.sync();}}
            }}return;},
            Command::ExtensionEnable{id,enabled}=>{if self.extension_pending.is_none()&&!self.extension_busy&&self.extensions.iter().any(|e|&e.id==id){self.extension_activity="";self.close_extension_popup();self.extension_run(extensions::Operation::Enable(id.clone(),*enabled));}return;},
            Command::ExtensionRemove{id}=>{if self.extension_pending.is_none()&&!self.extension_busy&&self.extensions.iter().any(|e|&e.id==id){self.extension_activity="";self.close_extension_popup();self.extension_run(extensions::Operation::Remove(id.clone()));}return;},
            Command::ExtensionPin{id}=>{if self.extensions.iter().any(|e|&e.id==id){if self.disk.extension_pins.contains(id){self.disk.extension_pins.retain(|p|p!=id);}else if self.disk.extension_pins.len()<5{self.disk.extension_pins.push(id.clone());}self.save();self.sync();}return;},
            Command::ExtensionOpen{id,options,anchor}=>{self.open_extension(id,*options,*anchor);return;},
            Command::ExtensionClose=>{self.close_extension_popup();return;},
            Command::ExtensionManager=>{self.open_extension_menu();return;},
            // Accent updates must not dismantle the open colour picker / Easy Setup overlay.
            Command::AccentColour{colour}=>{self.disk.settings.set_accent(colour);self.save();self.sync();return;},
            Command::FrameAppearance{theme,animations,colour,radius}=>{if valid_frame_theme(theme){self.disk.settings.frame_theme=theme.clone();self.disk.settings.ui_animations=*animations;self.disk.settings.frame_colour=colour.clone().filter(|v|valid_frame_colour(v));self.disk.settings.frame_radius=radius.filter(|r|*r<=24);self.save();}self.sync();return;},
            Command::EasySetup { easy, accent, sidebar, online_suggestions, reduce_motion, control } => { self.disk.settings.easy=easy.clone();
                if !matches!(self.disk.settings.easy.tab_alignment.as_str(),"left"|"centre"|"right"){ self.disk.settings.easy.tab_alignment="centre".into(); }
                self.disk.settings.easy.wallpaper_dim=self.disk.settings.easy.wallpaper_dim.min(90); if !["cover","contain","stretch"].contains(&self.disk.settings.easy.wallpaper_fit.as_str()){self.disk.settings.easy.wallpaper_fit="cover".into();} self.disk.settings.set_accent(accent); self.disk.settings.sidebar=*sidebar;self.disk.settings.online_suggestions=*online_suggestions;self.disk.settings.control=control.clone();self.disk.settings.control.normalize();self.filter.configure(&self.disk.settings.control);self.set_motion(*reduce_motion);self.apply_policy();self.resize();self.save();self.sync();return; },
            Command::Suggest { id, query } => {
                if self.disk.settings.online_suggestions && self.disk.settings.search == "google" && suggestion_query(query) { let _ = self.suggest_tx.send((*id, query.clone())); }
                return;
            }
            Command::SidebarMove{id,target,after}=>{
                if let Some(links)=self.disk.sidebar_links.as_mut(){
                    if reorder_apps(links,id,target,*after){self.save();self.sync();}
                }
                return;
            }
            Command::Overlay { rects } => { self.overlay=rects.iter().copied().take(6).collect(); self.layer(); return; }
            Command::Omnibox { open } => { if *open{self.close_extension_popup();}self.set_omnibox(*open); return; }
            Command::MainMenu { open } => { if *open { self.close_extension_popup();self.set_omnibox(false); } self.set_main_menu(*open); return; }
            Command::SidebarBuiltin{id}=>{
                sidebar::toggle(&mut self.disk, id);
                self.save();self.sync();return;
            },
            Command::SidebarAdd{title,url}=>{
                match dial_values(title,url,"#5865f2") {
                    Ok((title,url,colour))=>{
                        let links=self.disk.sidebar_links.get_or_insert_with(Vec::new);
                        if let Some(existing)=links.iter().find(|d|d.url==url) {
                            let key=format!("link:{}",existing.id);
                            self.disk.sidebar_hidden.retain(|id|id!=&key);
                        } else if links.len()<31 {
                            links.push(SpeedDial{id:uuid::Uuid::new_v4().to_string(),title,url,colour,icon:None});
                        } else { self.notice="Remove a sidebar shortcut before adding another.".into(); }
                    }
                    Err(e)=>self.notice=e,
                }
                self.save();self.sync();return;
            },
            Command::SidebarRemove{id}=>{
                if self.disk.sidebar_links.as_ref().is_some_and(|links|links.iter().any(|d|d.id==*id&&d.url==spotify::HOME)) {
                    self.spotify=None;
                    self.resize();
                }
                let key=format!("link:{id}");self.disk.sidebar_hidden.retain(|v|v!=&key);if let Some(v)=&mut self.disk.sidebar_links{v.retain(|d|d.id!=*id);}self.save();self.sync();return;},
            Command::SidebarToggle=>{self.disk.settings.sidebar=!self.disk.settings.sidebar;self.resize();self.save();self.sync();return;},
            Command::Zoom { step } => { let i=self.current(); if self.panel.is_empty() { let t=&mut self.tabs[i]; if let Some(v)=&t.view { let z=if *step==0 {100} else {(i32::from(t.zoom)+i32::from(*step).signum()*10).clamp(25,500) as u16}; if v.zoom(f64::from(z)/100.).is_ok() {t.zoom=z;if let Some(o)=web_origin(&t.data.url){self.disk.zoom_sites.insert(o,z);self.zoom_dirty=true;}if let Some(c)=&self.chrome{let _=c.evaluate_script(&format!("window.velocityZoom && window.velocityZoom({},{});",t.id,z));}} } } return; }
            Command::MathAi{request,text,model,image,capture}=>{
                if !self.panel.is_empty(){return;}
                let tab=&self.tabs[self.current()];
                if !sparx_site(&tab.data.url)||!tab.view.as_ref().and_then(|v|v.url().ok()).is_some_and(|u|sparx_site(&u)){return;}
                let (id,generation,epoch,request)=(tab.id,tab.generation,tab.navigation_epoch,*request);
                let p=self.proxy.clone();
                let Some(job)=math_ai::Job::acquire() else{let _=p.send_event(Event::MathAiResult(id,generation,epoch,request,Err("A local AI request is already running.".into())));return;};
                if *capture {
                    if tab.loading{let _=p.send_event(Event::MathAiResult(id,generation,epoch,request,Err("The page is still loading. Retry after it finishes.".into())));return;}
                    let Some(v)=&tab.view else{return;};
                    let text=text.chars().take(5000).collect::<String>();let model=model.clone();let q=p.clone();
                    if let Err(e)=control::capture_page(v,move |bytes|{let _=q.send_event(Event::MathCapture(id,generation,epoch,request,job,text,model,bytes));}){
                        let _=p.send_event(Event::MathAiResult(id,generation,epoch,request,Err(format!("Could not start page capture: {e}"))));
                    }return;
                }
                let selected=if *image{match math_ai::pick_image(){Some(path)=>Some(path),None=>{let _=p.send_event(Event::MathAiResult(id,generation,epoch,request,Err("Image selection cancelled.".into())));return;}}}else{None};
                let text=text.chars().take(5000).collect::<String>();let model=model.clone();
                std::thread::spawn(move||{let result=math_ai::solve(job,text,model,selected);let _=p.send_event(Event::MathAiResult(id,generation,epoch,request,result));});
                return;
            },
            Command::MathFill{request,page_key,answer}=>{
                if !self.panel.is_empty()||page_key.len()>32||answer.len()>80||answer.is_empty()||!answer.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'+'|b'-'|b'.'|b'/')){return;}
                let t=&self.tabs[self.current()];
                if t.loading||!sparx_site(&t.data.url){return;}
                if let Some(v)=&t.view{
                    if !v.url().ok().is_some_and(|u|sparx_site(&u)){return;}
                    let scanner=include_str!("../ui/math-scan.js");
                    let key=serde_json::to_string(page_key).unwrap_or_default();let answer=serde_json::to_string(answer).unwrap_or_default();
                    // Re-scan immediately before writing to ensure that the result still belongs to this question.
                    let script=format!("(()=>{{const page=({scanner});const key={key},answer={answer};return ({fill})(page,key,answer);}})()",fill=include_str!("../ui/math-fill.js"));
                    let p=self.proxy.clone();let id=t.id;let generation=t.generation;let epoch=t.navigation_epoch;let request=*request;
                    let _=v.evaluate_script_with_callback(&script,move |s|{if s.len()<1024{let _=p.send_event(Event::MathFilled(id,generation,epoch,request,s));}});
                }return;
            },
            Command::MathScan{request}=>{
                if !self.panel.is_empty(){return;}
                let t=&self.tabs[self.current()];
                if !sparx_site(&t.data.url){return;}
                if let Some(v)=&t.view{
                    if !v.url().ok().is_some_and(|u|sparx_site(&u)){return;}
                    let p=self.proxy.clone();let id=t.id;let gen=t.generation;let epoch=t.navigation_epoch;let request=*request;
                    let _=v.evaluate_script_with_callback(include_str!("../ui/math-scan.js"),move |s|{if s.len()<32768{let _=p.send_event(Event::MathScanResult(id,gen,epoch,request,s));}});
                }return;
            },
            Command::ReaderSelection=>{if self.panel.is_empty(){let t=&self.tabs[self.current()];if let Some(v)=&t.view{let p=self.proxy.clone();let id=t.id;let gen=t.generation;let _=v.evaluate_script_with_callback("(()=>String(window.__velocitySelectedText?.()||getSelection()||'').slice(0,30000))()",move |s|{let _=p.send_event(Event::ReaderText(id,gen,s));});}}return;},
            Command::DownloadAction{id,action}=>{
                match action.as_str(){
                    // Clearing is a history operation. Never delete a downloaded file.
                    "clear"=>{self.disk.downloads.retain(DownloadRow::active);self.save();self.sync();},
                    "remove"=>{self.disk.downloads.retain(|d|d.id.as_str()!=id.as_str()||d.active());self.save();self.sync();},
                    "reveal"=>{
                        #[cfg(windows)] if let Some(d)=self.disk.downloads.iter().find(|d|d.id.as_str()==id.as_str()&&matches!(d.status.as_str(),"Completed"|"Saved")){
                            let path=Path::new(&d.path);
                            if path.is_absolute()&&path.is_file(){
                                if let Err(e)=std::process::Command::new("explorer.exe").arg(format!("/select,{}",path.display())).spawn(){self.notice=format!("Could not show download: {e}");self.sync();}
                            }else{self.notice="This downloaded file has been moved or removed.".into();self.sync();}
                        }
                    },
                    "pause"|"resume"|"cancel"=>{if let Err(e)=control::download_action(&id,&action){self.notice=e;self.sync();}control::poll_downloads(&self.proxy);},
                    _=>{}
                }
                return;
            },
            Command::AdSkipCheck { request } => {
                let t=&self.tabs[self.current()];let id=t.id;let generation=t.generation;let request=*request;
                let p=self.proxy.clone();let mut sent=false;
                if self.panel.is_empty()&&control::youtube_video_site(&t.data.url)&&!t.sleeping&&!t.pending {
                    if let Some(v)=&t.view {
                        let js=format!("{}\nwindow.__velocityAdsCheck ? window.__velocityAdsCheck() : 'missing';",media_controls(&self.disk.settings,&t.data.url));
                        let callback=p.clone();
                        sent=v.evaluate_script_with_callback(&js,move |result|{
                            // Website-controlled values are diagnostic only, never executed or displayed verbatim.
                            let decoded=serde_json::from_str::<String>(&result).ok();
                            let status=match decoded.as_deref().or(Some(result.trim())){
                                Some("off")=>"off",Some("waiting")=>"waiting",Some("not_ready")=>"not_ready",Some("countdown")=>"countdown",Some("pressed")=>"pressed",Some("remaining")=>"remaining",Some("blocked")=>"blocked",Some("error")=>"error",_=>"missing"
                            };
                            let _=callback.send_event(Event::AdSkipResult(request,id,generation,status));
                        }).is_ok();
                    }
                }
                if !sent{let _=p.send_event(Event::AdSkipResult(request,id,generation,"missing"));}
                return;
            }
            Command::Find { query, backwards, request } => { let p=self.proxy.clone(); let id=*request; let q=query.chars().take(300).collect::<String>(); let mut sent=false; if !q.is_empty() && self.panel.is_empty() {if let Some(v)=&self.tabs[self.current()].view {let encoded=serde_json::to_string(&q).unwrap_or_default();let js=format!("(()=>{{try{{return window.find({encoded},false,{backwards},true,false,false,false);}}catch(e){{return false;}}}})()");let callback=p.clone();sent=v.evaluate_script_with_callback(&js,move |result|{let _=callback.send_event(Event::FindResult(id,result.trim()=="true"));}).is_ok();}} if !sent {let _=p.send_event(Event::FindResult(id,false));} return; }
            Command::Fullscreen => { if self.site_fullscreen.is_some(){self.leave_site_fullscreen();return;} self.set_main_menu(false); if let Some(w)=&self.window { if w.fullscreen().is_some(){exit_borderless(w,&mut self.fullscreen_restore);}else{enter_borderless(w,&mut self.fullscreen_restore);} } self.resize();self.refresh_viewport_later();return; }
            _ => {}
        }
        self.set_omnibox(false);
        self.set_main_menu(false);
        if !self.overlay.is_empty(){self.overlay.clear();self.layer();}
        if let Some(c)=&self.chrome{let _=c.evaluate_script("window.velocityDismissPopups && window.velocityDismissPopups();");}
        self.notice.clear();
        match cmd {
            Command::OpenChatgpt=>{
                let existing=self.tabs.iter().find(|t|Url::parse(&t.data.url).is_ok_and(|u|u.scheme()=="https"&&u.host_str()==Some("chatgpt.com")&&u.username().is_empty()&&u.password().is_none())).map(|t|t.id);
                if let Some(id)=existing{self.select(id);}else{self.new_tab("https://chatgpt.com/".into());}
            },
            Command::ChooseWallpaper=>{
                {
                    match artwork::choose_wallpaper(&self.dir){Ok(Some(id))=>{self.disk.settings.wallpaper_image=Some(id);if self.disk.settings.mods.active.is_some(){self.disk.settings.mods.wallpaper=false;self.notice="Personal wallpaper saved. Apply a VelMod to switch back.".into();}else{self.notice="Wallpaper saved.".into();}},Ok(None)=>{},Err(e)=>self.notice=e}
                }
            },
            Command::ClearWallpaper=>{self.disk.settings.wallpaper_image=None;},
            Command::ChooseDialIcon{id}=>{
                if self.disk.speed_dials.get_or_insert_with(default_dials).iter().any(|d|d.id==id){
                    match artwork::choose(&self.dir,128){Ok(Some(icon))=>{if let Some(d)=self.disk.speed_dials.as_mut().and_then(|ds|ds.iter_mut().find(|d|d.id==id)){d.icon=Some(icon);self.notice="Shortcut icon saved.".into();}},Ok(None)=>{},Err(e)=>self.notice=e}
                }
            },
            Command::ClearDialIcon{id}=>{if let Some(d)=self.disk.speed_dials.get_or_insert_with(default_dials).iter_mut().find(|d|d.id==id){d.icon=None;}},
            Command::DialSave{id,title,url,colour}=>{
                match dial_values(&title,&url,&colour){
                    Ok((title,url,colour))=>{
                        let dials=self.disk.speed_dials.get_or_insert_with(default_dials);
                        if let Some(id)=id{
                            if let Some(d)=dials.iter_mut().find(|d|d.id==id){d.title=title;d.url=url;d.colour=colour;self.notice="Shortcut updated.".into();}
                            else{self.notice="Shortcut not found.".into();}
                        }else if dials.len()<100{
                            dials.push(SpeedDial{id:uuid::Uuid::new_v4().to_string(),title,url,colour,icon:None});self.notice="Shortcut added.".into();
                        }else{self.notice="Speed Dial supports up to 100 shortcuts.".into();}
                    },
                    Err(e)=>self.notice=e,
                }
            },
            Command::DialRemove{id}=>{self.disk.speed_dials.get_or_insert_with(default_dials).retain(|d|d.id!=id);},
            Command::DialMove{id,target}=>{
                let dials=self.disk.speed_dials.get_or_insert_with(default_dials);
                if let (Some(from),Some(to))=(dials.iter().position(|d|d.id==id),dials.iter().position(|d|d.id==target)){if from!=to{let d=dials.remove(from);dials.insert(to,d);}}
            },
            Command::DialReset=>{self.disk.speed_dials=Some(default_dials());},
            Command::SetupOpen=>self.open_setup(),
            Command::SetupSkip=>{if self.panel=="setup"{self.finish_setup();}},
            Command::SetupFinish{accent,appearance,search,ads,trackers,memory_mb,youtube_saver,youtube_pause_background,cursor_glow,auto_updates,password_autosave,general_autofill,vault_suggestions}=>{
                if self.panel=="setup"{
                    self.disk.settings.set_accent(&accent);
                    if ["dark","light","auto"].contains(&appearance.as_str()){self.disk.settings.easy.appearance=appearance;}
                    if ["google","bing","duck","brave"].contains(&search.as_str()){self.disk.settings.search=search;}
                    self.disk.settings.control.ads=ads;self.disk.settings.control.trackers=trackers;self.disk.settings.control.memory_mb=memory_mb;
                    self.disk.settings.control.youtube_saver=youtube_saver;self.disk.settings.control.youtube_pause_background=youtube_pause_background&&youtube_saver;
                    self.disk.settings.control.normalize();self.disk.settings.cursor_glow=cursor_glow;self.disk.settings.auto_updates=auto_updates;
                    self.disk.settings.password_autosave=password_autosave;self.disk.settings.general_autofill=general_autofill;self.disk.settings.vault_suggestions=vault_suggestions;self.configure_passwords();
                    self.filter.configure(&self.disk.settings.control);self.apply_policy();self.finish_setup();
                }
            },
            Command::DetectProfiles=>{},
            Command::ImportDetected{id,bookmarks,history}=>{if matches!(self.panel.as_str(),"settings"|"setup"){self.notice=browser_import::import_detected(&mut self.disk,&self.source_profiles,&id,bookmarks,history);}},
            Command::ImportProfile{browser,bookmarks,history}=>{if matches!(self.panel.as_str(),"settings"|"setup"){self.notice=browser_import::import_profile(&mut self.disk,&browser,bookmarks,history);}},
            Command::ImportPasswords=>{if matches!(self.panel.as_str(),"settings"|"setup"){self.notice=browser_import::import_passwords(&mut self.disk);}},
            Command::ImportTabs=>{if matches!(self.panel.as_str(),"settings"|"setup"){match browser_import::import_tabs(){
                Ok(urls)=>{let total=urls.len();let mut existing:std::collections::HashSet<String>=self.tabs.iter().map(|t|t.data.url.clone()).collect();let mut added=0;for url in urls{if self.tabs.len()>=TAB_LIMIT{break;}if existing.insert(url.clone()){self.insert(SavedTab{url:url.clone(),title:url,pinned:false,group:None});added+=1;}}self.notice=format!("Imported {added} of {total} unique URLs as unloaded tabs. Existing URLs skipped; 4096-tab limit applies.");},
                Err(e)=>self.notice=e,
            }}},
            Command::PasswordSave{site,username,password}=>{if self.panel=="settings"{let origin=Url::parse(&site).ok().filter(|u|u.scheme()=="https"&&u.host_str().is_some()&&u.username().is_empty()&&u.password().is_none()).map(|u|u.origin().ascii_serialization());if let Some(site)=origin.filter(|_|!password.is_empty()&&password.len()<=1000&&username.len()<=300){let id=self.disk.logins.iter().find(|x|x.site==site&&x.username==username).map(|x|x.id.clone()).unwrap_or_else(||uuid::Uuid::new_v4().to_string());match passwords::save(&id,&password){Ok(())=>{self.disk.logins.retain(|x|x.id!=id);self.disk.logins.push(passwords::Login{id,site,username});self.notice="Login saved to Windows Credential Manager.".into();},Err(e)=>self.notice=format!("Could not save login: {e}")}}else{self.notice="Enter a valid HTTPS website and a nonempty password (max 1000 bytes).".into();}}},
            Command::PasswordCopy{id}=>{if self.panel=="settings"&&self.disk.logins.iter().any(|x|x.id==id){self.notice=match passwords::copy(&id){Ok(())=>"Password copied. Clear your clipboard after use.".into(),Err(e)=>format!("Copy failed: {e}")};}},
            Command::PasswordRemove{id}=>{if self.panel=="settings"&&self.disk.logins.iter().any(|x|x.id==id){match passwords::remove(&id){Ok(())=>{self.disk.logins.retain(|x|x.id!=id);self.notice="Login removed.".into();},Err(e)=>self.notice=format!("Remove failed: {e}")}}},
            Command::PasswordOptions{autosave,autofill,vault_suggestions}=>{self.disk.settings.password_autosave=autosave;self.disk.settings.general_autofill=autofill;self.disk.settings.vault_suggestions=vault_suggestions;self.configure_passwords();},
            Command::CursorGlow{enabled,size}=>{self.disk.settings.cursor_glow=enabled;self.disk.settings.cursor_glow_size=size.clamp(40,240);},
            Command::ModRefresh=>{if self.panel=="mods"{self.refresh_mods(true);}},
            Command::ModImport=>{if self.panel=="mods"&&!self.mods_refreshing&&self.mod_download.is_none(){
                let keys=self.disk.settings.mods.catalogue.iter().map(|m|m.source_id.clone()).collect::<Vec<_>>();
                let room=64usize.saturating_sub(self.disk.settings.mods.catalogue.iter().filter(|m|m.remote.is_none()).count());
                match local_mods::choose(&self.dir,&keys,room){
                    Ok(Some(packs))=>{let count=packs.len();self.disk.settings.mods.catalogue.extend(packs);self.notice=if count==0{"These mods are already in your local library.".into()}else{format!("Imported {count} local VelMods.")};},
                    Ok(None)=>{},Err(e)=>self.notice=e
                }
            }},
            Command::ModDelete{id}=>{if self.panel=="mods"&&self.disk.settings.mods.catalogue.iter().any(|m|m.id==id&&m.remote.is_none()){
                match local_mods::remove(&self.dir,&id){Ok(())=>{self.disk.settings.remove_mod(&id);self.disk.settings.mods.catalogue.retain(|m|m.id!=id);self.notice="Local mod deleted.".into();},Err(e)=>self.notice=e}
            }},
            Command::ModActivate{id}=>{if self.panel=="mods"{
                if let Some(m)=self.disk.settings.mods.catalogue.iter().find(|m|m.id==id).cloned(){
                    if self.mod_download.is_some(){self.mods_status="Another mod is downloading. Please wait.".into();}
                    else if m.remote.is_some(){
                        self.mod_download=Some(id.clone());self.mods_status=format!("Preparing {}…",m.name);
                        let dir=self.dir.clone();let p=self.proxy.clone();std::thread::spawn(move||{let result=public_mods::download(&dir,&m);let _=p.send_event(Event::ModDownloaded(id,result));});
                    }else if local_mods::available(&self.dir,&id){self.disk.settings.activate_mod(&id);}
                    else{self.notice="This mod's local media is missing. Reimport the pack.".into();}
                }
            }},
            Command::ModDeactivate=>{if self.panel=="mods"{self.disk.settings.deactivate_mod();}},
            Command::ModRemove{id}=>{if self.panel=="mods"&&self.mod_download.as_deref()!=Some(&id){self.disk.settings.remove_mod(&id);if self.disk.settings.mods.catalogue.iter().any(|m|m.id==id&&m.remote.is_some()){let _=fs::remove_file(self.dir.join("velmods").join(&id).join("video.mp4"));}}},
            Command::ModOptions{wallpaper,sound,live}=>{if self.panel=="mods"{self.disk.settings.mods.wallpaper=wallpaper;self.disk.settings.mods.sound=sound;self.disk.settings.mods.live=live;}},
            Command::AccentColour{..}|Command::FrameAppearance{..}=>{},
            Command::ResetSettings=>{self.spotify=None;let catalogue=std::mem::take(&mut self.disk.settings.mods.catalogue);self.disk.settings=Settings::default();self.disk.settings.mods.catalogue=catalogue;self.filter.configure(&self.disk.settings.control);self.set_motion(self.disk.settings.reduce_motion);self.configure_passwords();self.resize();self.notice="Settings reset. Bookmarks, history, passwords and extensions kept.".into();},
            Command::YoutubeLite=>{self.switch_youtube();return;},
            Command::Control{mut control,reduce_motion}=>{control.normalize();self.disk.settings.control=control;self.filter.configure(&self.disk.settings.control);self.set_motion(reduce_motion);self.apply_policy();},
            Command::MathFill{..}|Command::MathAi{..}|Command::MathScan{..}|Command::ReaderSelection|Command::DownloadAction{..}|Command::SidebarToggle=>{},
            Command::SidebarBuiltin{..}|Command::SidebarAdd{..}|Command::SidebarRemove{..}=>{},
            Command::Spotify{action}=>{self.spotify_action(&action);return;},
            Command::SidebarOpen{url}=>{
                if url==spotify::HOME {self.spotify_action("toggle");return;}
                if allowed(&url){self.new_tab(url);}
            },
            Command::MuteTab{id}=>{if let Some(i)=self.index(id){let t=&mut self.tabs[i];let on=!t.muted;if let Some(v)=&t.view{if control::mute(v,on).is_ok(){t.muted=on;if on{t.audio=false;t.last_audio=None;t.last_active=Instant::now();let _=v.evaluate_script("document.querySelectorAll(\'audio,video\').forEach(m=>m.pause())");}else{control::resume(v);t.sleeping=false;}}}else{t.muted=on;}}},
            Command::Reader=>{if let Some(c)=&self.chrome{let _=c.evaluate_script("window.velocityReaderToggle && window.velocityReaderToggle();");}},
            Command::Ready|Command::Presented=>{}, Command::New=>{self.new_tab(HOME.into());self.schedule_session_save();return;}, Command::Select{id}=>{self.select(id);self.schedule_session_save();return;}, Command::Close{id}=>{self.close(id);self.schedule_session_save();return;}, Command::CloseNewTabs{keep_active}=>self.close_new_tabs(keep_active),
            Command::Navigate{text}=>{self.navigate(&text);self.schedule_session_save();return;},
            Command::Open{url}=>{if allowed(&url){self.navigate(&url);self.schedule_session_save();}return;},
            Command::Home=>{self.navigate(HOME);self.schedule_session_save();return;},
            Command::Back=>{let i=self.current();if let Some(v)=&self.tabs[i].view{if v.can_go_back().unwrap_or(self.tabs[i].back){let _=v.go_back();}}return;}, Command::Forward=>{let i=self.current();if let Some(v)=&self.tabs[i].view{if v.can_go_forward().unwrap_or(self.tabs[i].forward){let _=v.go_forward();}}return;},
            Command::Reload=>{let i=self.current(); if let Some(v)=&self.tabs[i].view{let _=v.reload();}else{self.show(false);}return;},
            Command::Reopen=>{if let Some(d)=self.closed.pop_front(){if self.tabs.len()<TAB_LIMIT{let id=self.insert(d);self.normalize_groups();self.select(id);}}},
            Command::Bookmark=>{let d=self.tabs[self.current()].data.clone();if allowed(&d.url){if let Some(i)=self.disk.bookmarks.iter().position(|b|b.url==d.url){self.disk.bookmarks.remove(i);self.notice="Bookmark removed".into();}else{self.disk.bookmarks.insert(0,Entry{url:d.url,title:d.title});self.notice="Bookmark saved".into();}}},
            Command::RemoveHistory{index,key}=>{
                if self.panel=="history" {
                    history::remove(&mut self.disk.history,index,&key);
                }
            },
            Command::RemoveBookmark{url}=>self.disk.bookmarks.retain(|b|b.url!=url), Command::ClearHistory=>{self.disk.history.clear();self.disk.favicons.clear();self.history_page=0;self.history_query.clear();},
            Command::Panel{name}=>{if name=="settings"{self.open_settings();}else if name=="mods"{self.new_tab(MODS_URL.into());}else if ["history","bookmarks","performance","about","downloads"].contains(&name.as_str()){if self.panel==name{self.panel=base_panel(&self.tabs[self.current()].data.url);}else{if name=="history"{self.history_page=0;self.history_query.clear();}self.panel=name;}self.show(false);}else if name==""{self.panel=base_panel(&self.tabs[self.current()].data.url);self.show(false);}},
            Command::Sleep=>{
                let mut n=0;
                for t in &mut self.tabs{
                    if t.downloads.get()>0||t.id==self.active||self.detached.contains_key(&t.id)||t.data.pinned||t.loading||t.pending||t.audio||recently_audible(t.last_audio)||control::protected_site(&t.data.url){continue;}
                    let Some(v)=&t.view else{continue;};
                    if !control::quiet(v){continue;}
                    if t.sleeping{control::resume(v);t.sleeping=false;}
                    let Ok(url)=v.url() else{continue;};
                    if !allowed(&url)||control::protected_site(&url){continue;}
                    let p=self.proxy.clone();let id=t.id;let gen=t.generation;let epoch=t.navigation_epoch;
                    t.last_probe=Some(Instant::now());
                    if v.evaluate_script_with_callback("Boolean(document.hidden && window.__velocityCanSleep && window.__velocityCanSleep())",move |s|{let _=p.send_event(Event::SleepProbe(id,gen,epoch,url.clone(),true,s.trim()=="true"));}).is_ok(){n+=1;}
                }
                self.notice=format!("Checking {n} inactive tab(s). Only eligible pages will unload; active media and edited pages are protected.");
            },
            Command::Pin{id}=>{if let Some(i)=self.index(id){self.tabs[i].data.pinned=!self.tabs[i].data.pinned;if self.tabs[i].data.pinned{self.tabs[i].data.group=None;}self.normalize_groups();self.apply_policy();}},
            Command::Duplicate{id}=>{if let Some(i)=self.index(id){let url=self.tabs[i].data.url.clone();self.new_tab(url);}},
            Command::MoveTab{id,target}=>{if let (Some(a),Some(b))=(self.index(id),self.index(target)){if a!=b&&self.tabs[a].data.pinned==self.tabs[b].data.pinned&&!self.detached.contains_key(&id)&&!self.detached.contains_key(&target){let group=self.tabs[b].data.group.clone();let mut t=self.tabs.remove(a);t.data.group=group;self.tabs.insert(b,t);self.normalize_groups();self.expand_active_group();}}},
            Command::GroupCreate{id,name,colour}=>{let group=TabGroup{id:uuid::Uuid::new_v4().to_string(),name:group_name(&name),colour:group_colour(&colour),collapsed:false};self.assign_group(id,Some(group));},
            Command::GroupAssign{id,group}=>{match group{None=>self.assign_group(id,None),Some(group)=>{if let Some(g)=self.group(&group){self.assign_group(id,Some(g));}}}},
            Command::GroupEdit{group,name,colour}=>{let name=group_name(&name);let colour=group_colour(&colour);for t in &mut self.tabs{if let Some(g)=&mut t.data.group{if g.id==group{g.name=name.clone();g.colour=colour.clone();}}}},
            Command::GroupToggle{group}=>self.toggle_group(&group),
            Command::GroupUngroup{group}=>{for t in &mut self.tabs{if t.data.group.as_ref().is_some_and(|g|g.id==group){t.data.group=None;}}},
            Command::GroupNewTab{group}=>{if self.tabs.len()<TAB_LIMIT{if let Some(g)=self.group(&group){let mut d=SavedTab::home();d.group=Some(g);let id=self.insert(d);self.normalize_groups();self.select(id);}}},
            Command::DownloadsFolder=>{#[cfg(windows)] {if let Err(e)=std::process::Command::new("explorer.exe").arg("shell:Downloads").spawn(){startup_log(&self.dir,&format!("Downloads folder: {e}"));}}},
            Command::Downloads=>{self.panel="downloads".into();self.show(false);},
            Command::Print=>{if self.panel.is_empty(){if let Some(v)=&self.tabs[self.current()].view{let _=v.print();}}},
            Command::MakeDefaultBrowser|Command::OpenDefaultApps|Command::RefreshDefaultBrowser|Command::DetachTab{..}|Command::VaultFill{..}|Command::HistoryPage{..}|Command::UpdateCheck|Command::UpdateDownload|Command::UpdatePreference{..}|Command::UpdateInstall|Command::ExtensionDownload{..}|Command::ExtensionCrx|Command::ExtensionRefresh|Command::ExtensionChoose|Command::ExtensionCancel|Command::ExtensionInstall|Command::ExtensionEnable{..}|Command::ExtensionRemove{..}|Command::ExtensionPin{..}|Command::ExtensionOpen{..}|Command::ExtensionClose|Command::ExtensionManager|Command::EasySetup{..}|Command::SidebarMove{..}|Command::Overlay{..}|Command::Suggest{..}|Command::Omnibox{..}|Command::MainMenu{..}|Command::Zoom{..}|Command::Find{..}|Command::AdSkipCheck{..}|Command::Fullscreen|Command::Exit|Command::WindowMinimize|Command::WindowMaximize|Command::WindowClose|Command::WindowDrag|Command::WindowResize{..}=>{},
            Command::Settings{search,restore,accent,sidebar,online_suggestions,reduce_motion}=>{if ["google","bing","duck","brave"].contains(&search.as_str()){self.disk.settings.search=search;}self.disk.settings.set_accent(&accent);self.disk.settings.restore=restore;self.disk.settings.sidebar=sidebar;self.disk.settings.online_suggestions=online_suggestions;self.set_motion(reduce_motion);self.resize();},
            Command::CloseOthers{id}=>{if self.index(id).is_some(){let ids:Vec<_>=self.tabs.iter().filter(|t|t.id!=id&&!t.data.pinned&&!self.detached.contains_key(&t.id)).map(|t|t.id).collect();self.select(id);for other in ids{self.close(other);}}},
        }
        self.save();self.sync();
    }
}
impl ApplicationHandler<Event> for App {
    fn resumed(&mut self, el:&ActiveEventLoop) {
        if self.window.is_some(){return;}
        let attrs=Window::default_attributes().with_title("Velocity Browser").with_window_icon(application_icon()).with_inner_size(LogicalSize::new(1400.,900.)).with_min_inner_size(LogicalSize::new(720.,480.)).with_maximized(true).with_visible(false);
        #[cfg(windows)] let attrs={use winit::platform::windows::WindowAttributesExtWindows;attrs.with_taskbar_icon(application_icon()).with_decorations(false).with_undecorated_shadow(true)};
        let w=el.create_window(attrs).expect("window creation"); self.window=Some(w);
        let _ = fs::write(self.dir.join("startup.log"), concat!("Velocity v",env!("VELOCITY_PUBLIC_VERSION")," (build ",env!("CARGO_PKG_VERSION"),") startup\n"));
        startup_log(&self.dir, "Native window created");
        let r=self.rect(false);let p=self.proxy.clone();let p_load=self.proxy.clone();
        let log_protocol=self.dir.clone();let log_nav=self.dir.clone();let log_ipc=self.dir.clone();
        let background=if self.disk.settings.easy.appearance=="light"{(245,246,250,255)}else{(16,17,22,255)};
        let result=WebViewBuilder::new_with_web_context(&mut self.chrome_context)
            .with_background_color(background)
            .with_custom_protocol("velocityui".into(), move |_, request| {
                if request.uri().path()=="/media/beancat.mp4"{return bean_cat::response(&request);}
                if request.uri().path().starts_with("/mods-media/"){return local_mods::response(&log_protocol,&request);}
                if request.method()==wry::http::Method::GET && request.uri().path().starts_with("/artwork/") {
                    if let Some(bytes)=artwork::read(&log_protocol,request.uri().path()){
                        return wry::http::Response::builder().status(200).header("Content-Type",if request.uri().path().ends_with(".gif"){"image/gif"}else{"image/png"}).header("X-Content-Type-Options","nosniff").header("Cache-Control","private, max-age=86400").body(Cow::Owned(bytes)).expect("artwork response");
                    }
                }
                let valid = request.method() == wry::http::Method::GET && request.uri().path() == "/index.html";
                if valid { startup_log(&log_protocol, "Serving embedded interface HTML"); }
                wry::http::Response::builder()
                    .status(if valid {200} else {404})
                    .header("Content-Type", "text/html; charset=utf-8")
                    .header("Cache-Control", "no-store")
                    .body(if valid {Cow::Owned(branded_html(SHELL).into_bytes())} else {Cow::Borrowed(&b"Not found"[..])})
                    .expect("static response")
            })
            .with_url(SHELL_URL).with_bounds(r).with_visible(true).with_focused(false)
            .with_navigation_handler(move |u| { let ok=shell_url(&u) || u=="about:blank"; startup_log(&log_nav, if ok {"Interface navigation allowed"} else {"Interface navigation denied"}); ok })
            .with_new_window_req_handler(|_,_|NewWindowResponse::Deny)
            .with_on_page_load_handler(move |e,_| { if matches!(e,PageLoadEvent::Finished) { let _=p_load.send_event(Event::ShellLoaded); } })
            .with_ipc_handler(move |request| {
                if !shell_url(&request.uri().to_string()) { startup_log(&log_ipc, "Interface message rejected: unexpected origin"); return; }
                if let Some(c)=cad_files::parse_request(request.body()){
                    let _=p.send_event(Event::CadFile(c));return;
                }
                if request.body().len()<16384 {
                    if let Ok(c)=serde_json::from_str::<Command>(request.body()) { let _=p.send_event(Event::Ui(c)); }
                    else if let Ok(v)=serde_json::from_str::<serde_json::Value>(request.body()) {
                        if v.get("cmd").and_then(|x|x.as_str())==Some("ui_error") { let msg=v.get("message").and_then(|x|x.as_str()).unwrap_or("Unknown interface error"); let _=p.send_event(Event::ShellError(msg.chars().take(500).collect())); }
                    }
                }
            })
            .build_as_child(self.window.as_ref().unwrap());
        match result{
            Ok(c)=>{self.chrome=Some(c);self.resize();startup_log(&self.dir, "Interface WebView created");},
            Err(e)=>{startup_log(&self.dir,&format!("Interface WebView failed: {e}"));let _=fs::write(self.dir.join("startup-error.txt"),e.to_string());if let Some(w)=&self.window {w.set_decorations(true);w.set_title("Velocity - WebView startup failed (see startup.log)");w.set_visible(true);}return;}
        }
        let p=self.proxy.clone();std::thread::spawn(move || {std::thread::sleep(std::time::Duration::from_secs(8));let _=p.send_event(Event::ShellTimeout);});
    }
    fn window_event(&mut self, el:&ActiveEventLoop, window_id:WindowId, e:WindowEvent){
        if let Some(id)=self.detached.iter().find(|(_,d)|d.window.id()==window_id).map(|(id,_)|*id){
            match e{WindowEvent::CloseRequested=>self.close_detached(el,id),WindowEvent::Resized(_)|WindowEvent::ScaleFactorChanged{..}=>self.resize_detached(id),_=>{}}
            return;
        }
        if self.window.as_ref().is_some_and(|w|w.id()==window_id){match e{WindowEvent::CloseRequested=>self.close_main(el),WindowEvent::Focused(focused)=>{self.sync_wallpaper_focus();if focused{self.sync_window_frame();if self.panel=="settings"{self.sync();}}},WindowEvent::Resized(size)=>self.resize_at(size),WindowEvent::ScaleFactorChanged{..}=>self.resize(),_=>{}}}
    }
    fn user_event(&mut self,el:&ActiveEventLoop,e:Event){match e{
        Event::ModsRefreshed(result)=>{
            self.mods_refreshing=false;
            match result{
                Ok(packs)=>{
                    let count=packs.len();
                    // Keep old installed public mods when removed from discovery, and preserve all private imports.
                    let ids:std::collections::HashSet<_>=packs.iter().map(|m|m.id.clone()).collect();
                    let installed=self.disk.settings.mods.installed.clone();
                    self.disk.settings.mods.catalogue.retain(|m|m.remote.is_none()||(!ids.contains(&m.id)&&installed.contains(&m.id)));
                    let existing:std::collections::HashSet<_>=self.disk.settings.mods.catalogue.iter().map(|m|m.id.clone()).collect();
                    self.disk.settings.mods.catalogue.extend(packs.into_iter().filter(|m|!existing.contains(&m.id)));
                    self.disk.settings.normalize_appearance();self.mods_status=format!("{count} public mods available.");self.save();
                },
                Err(e)=>{self.mods_status=format!("{e} — showing cached mods.");}
            }self.sync();
        },
        Event::ModDownloaded(id,result)=>{
            if self.mod_download.as_deref()==Some(&id){self.mod_download=None;match result{
                Ok(())=>{self.disk.settings.activate_mod(&id);self.mods_status="Mod ready and applied.".into();self.save();},
                Err(e)=>{self.mods_status=format!("Could not download mod: {e}");}
            }self.sync();}
        },
        Event::CadFile(request)=>{
            let id=request.id();
            let result=if self.panel=="cad"&&self.tabs[self.current()].data.url==CAD_URL{
                cad_files::handle(request,self.window.as_ref())
            }else{serde_json::json!({"status":"error","message":"Open Velocity CAD before using its file controls."})};
            if let Some(c)=&self.chrome{let _=c.evaluate_script(&format!("window.velocityCadFileResult && window.velocityCadFileResult({id},{result});"));}
        },
        Event::ExtensionPopupDismiss(token)=>{if self.extension_popup.as_ref().is_some_and(|p|p.token==token){self.close_extension_popup();}},
        Event::ExtensionPopupProbe(token)=>self.probe_extension_popup(token),
        Event::ExtensionPopupMeasured(token,size)=>{
            if let Some(p)=self.extension_popup.as_mut().filter(|p|p.token==token){
                p.probing=false;
                if size.iter().all(|v|v.is_finite()&&*v>0.){
                    let updated=[size[0].clamp(240.,800.) as u32,size[1].clamp(120.,600.) as u32];
                    if updated!=p.size{p.size=updated;self.layer();}
                }
            }
        },
        Event::ExtensionPopupLink(token,url)=>{
            if self.extension_popup.as_ref().is_some_and(|p|p.token==token)&&allowed(&url){self.close_extension_popup();self.new_tab(url);}
        },
        Event::StoreInstallRequested(id,offered)=>{
            if self.extension_busy||self.extension_pending.is_some(){
                self.extension_status="Finish the current extension action, then retry Add to Chrome.".into();self.sync();
            }else{self.download_extension(&id,offered);}
            self.open_extension_menu();
        },
        Event::DownloadPrompt(id,path)=>{control::choose_download(&id,&path);},
        Event::DownloadPoll=>{control::poll_downloads(&self.proxy);},
        Event::WallpaperFocusPoll=>self.sync_wallpaper_focus(),
        #[cfg(windows)] Event::PollSkip=>youtube_skip::poll(self),
        #[cfg(windows)] Event::VerifySkip(target)=>youtube_skip::verify(self,target),
        #[cfg(windows)] Event::PressSkip(target,at,x,y)=>youtube_skip::press(self,target,at,x,y),
        Event::DownloadStart(id,url,path)=>{
            self.disk.downloads.insert(0,DownloadRow{id,url,path,status:"Downloading".into(),received:0,total:-1});
            trim_download_history(&mut self.disk.downloads);
            self.save();self.sync();
            if let Some(c)=&self.chrome{let _=c.evaluate_script("window.velocityShowDownloads && window.velocityShowDownloads();");}
        },
        Event::DownloadUpdate(id,received,total,status,path)=>{
            if let Some(d)=self.disk.downloads.iter_mut().find(|d|d.id==id){
                let changed=d.status!=status;
                d.received=received.max(0);d.total=total;d.status=status.into();
                if let Some(p)=path{d.path=p.to_string_lossy().into_owned();}
                if matches!(status,"Completed"|"Saved")&&d.total<=0{d.total=d.received;}
                if changed{trim_download_history(&mut self.disk.downloads);self.save();self.sync();}
                else if let Some(c)=&self.chrome{
                    let key=serde_json::to_string(&id).unwrap_or_default();
                    let _=c.evaluate_script(&format!("window.velocityDownloadProgress && window.velocityDownloadProgress({key},{received},{total});"));
                }
            }
        },
        Event::ZoomChanged(id,generation,z)=>{if let Some(i)=self.index(id){let t=&mut self.tabs[i];if t.generation==generation&&t.view.is_some()&&!t.loading&&t.zoom!=z{t.zoom=z;if let Some(o)=web_origin(&t.data.url){self.disk.zoom_sites.insert(o,z);self.zoom_dirty=true;}if id==self.active{if let Some(c)=&self.chrome{let _=c.evaluate_script(&format!("window.velocityZoom && window.velocityZoom({id},{z});"));}}}}},
        Event::MathCapture(id,generation,epoch,request,job,text,model,bytes)=>{
            if self.panel.is_empty()&&id==self.active&&self.index(id).is_some_and(|i|{
                let t=&self.tabs[i];!t.loading&&t.generation==generation&&t.navigation_epoch==epoch&&sparx_site(&t.data.url)&&t.view.as_ref().and_then(|v|v.url().ok()).is_some_and(|u|sparx_site(&u))
            }){
                let p=self.proxy.clone();
                match bytes{
                    Ok(bytes)=>{std::thread::spawn(move||{let result=math_ai::solve_capture(job,text,model,bytes);let _=p.send_event(Event::MathAiResult(id,generation,epoch,request,result));});},
                    Err(e)=>{let _=p.send_event(Event::MathAiResult(id,generation,epoch,request,Err(e)));},
                }
            }
        },
        Event::MathFilled(id,generation,epoch,request,s)=>{
            if self.panel.is_empty()&&id==self.active&&self.index(id).is_some_and(|i|{let t=&self.tabs[i];t.generation==generation&&t.navigation_epoch==epoch&&sparx_site(&t.data.url)}){
                if let Ok(value)=serde_json::from_str::<String>(&s){if let Some(c)=&self.chrome{let value=serde_json::to_string(&value).unwrap_or_default();let _=c.evaluate_script(&format!("window.velocityMathFilled && window.velocityMathFilled({id},{request},{value});"));}}
            }
        },
        Event::MathAiResult(id,generation,epoch,request,result)=>{
            if self.panel.is_empty()&&id==self.active&&self.index(id).is_some_and(|i|{
                let t=&self.tabs[i];t.generation==generation&&t.navigation_epoch==epoch&&sparx_site(&t.data.url)&&t.view.as_ref().and_then(|v|v.url().ok()).is_some_and(|u|sparx_site(&u))
            }){
                let value=match result{Ok(answer)=>serde_json::json!({"answer":answer}),Err(error)=>serde_json::json!({"error":error})};
                if let Some(c)=&self.chrome{let _=c.evaluate_script(&format!("window.velocityMathAi && window.velocityMathAi({id},{request},{value});"));}
            }
        },
        Event::MathScanResult(id,generation,epoch,request,s)=>{
            if self.panel.is_empty()&&id==self.active&&self.index(id).is_some_and(|i|{
                let t=&self.tabs[i];t.generation==generation&&t.navigation_epoch==epoch&&sparx_site(&t.data.url)&&t.view.as_ref().and_then(|v|v.url().ok()).is_some_and(|u|sparx_site(&u))
            }){
                if let Ok(mut value)=serde_json::from_str::<serde_json::Value>(&s){
                    if let Some(raw)=value.as_str(){if let Ok(decoded)=serde_json::from_str::<serde_json::Value>(raw){value=decoded;}}
                    // Re-serialize untrusted page output as data, never executable source.
                    let encoded=serde_json::to_string(&value).unwrap_or_else(|_|"null".into());
                    if let Some(c)=&self.chrome{let _=c.evaluate_script(&format!("window.velocityMathScan && window.velocityMathScan({id},{request},{encoded});"));}
                }
            }
        },
        Event::ReaderText(id,generation,s)=>{if id==self.active&&self.index(id).is_some_and(|i|self.tabs[i].generation==generation){let selected=serde_json::from_str::<String>(&s).unwrap_or_default();if let Some(c)=&self.chrome{let value=serde_json::to_string(&selected).unwrap_or_default();let _=c.evaluate_script(&format!("window.velocityReadSelection && window.velocityReadSelection({id},{value});"));}}},
        Event::AudioChanged(id,generation,on)=>{
            if let Some(i)=self.index(id){let t=&mut self.tabs[i];
                if t.generation==generation&&t.view.is_some(){
                    t.audio=on&&!t.muted;if !t.muted{t.last_audio=Some(Instant::now());}
                    if on&&!t.muted{if let Some(v)=&t.view{control::resume(v);control::low(v,false);}t.sleeping=false;t.low=false;}
                    self.sync();
                }
            }
        },
        Event::Favicon(id,generation,source,icon)=>{
            if let Some(i)=self.index(id){let t=&mut self.tabs[i];
                let origin=web_origin(&source);
                if t.generation==generation&&origin.is_some()&&t.view.as_ref().and_then(|v|v.url().ok()).and_then(|u|web_origin(&u))==origin{
                    if let (Some(o),Some(data))=(&origin,&icon){if self.disk.favicons.len()>=100&&!self.disk.favicons.contains_key(o){if let Some(key)=self.disk.favicons.keys().next().cloned(){self.disk.favicons.remove(&key);}}self.disk.favicons.insert(o.clone(),data.clone());}if t.favicon!=icon||t.favicon_origin!=origin{t.favicon=icon;t.favicon_origin=origin;self.save();self.sync();}
                }
            }
        },
        Event::SiteFullscreen(id,generation,on)=>self.site_fullscreen_changed(id,generation,on),
        Event::ExternalLaunchPending=>{
            #[cfg(windows)] if self.ready && self.window.is_some(){
                let requests=instance::take(&self.dir);
                if !requests.is_empty(){
                    self.main_hidden=false;
                    if let Some(w)=&self.window{w.set_visible(true);w.set_minimized(false);w.focus_window();}
                    for url in requests{if let Some(url)=instance::external_url(&url){self.new_tab(url);}}
                    self.save();self.sync();
                }
            }
        },
        Event::Ui(Command::DetachTab{id,drag})=>{if let Err(e)=self.detach_tab(el,id,drag){self.notice=e;self.sync();}},
        Event::DetachedUi(id,cmd)=>self.detached_action(id,cmd),
        Event::UpdateChecked(result)=>{self.update_busy=false;match result{Ok(r)=>{if self.update_release.as_ref().map(|v|(&v.version,&v.sha256))!=r.as_ref().map(|v|(&v.version,&v.sha256)){self.update_staged=None;}self.update_release=r;self.update_status=if self.update_staged.is_some(){self.ready_update_message()}else if self.update_release.is_some(){if updates::signed_updates_configured(){"A new version is available.".into()}else{"A new version is available. In-app installation requires a trusted publisher certificate.".into()}}else{"You are up to date.".into()};},Err(e)=>{self.update_status=e;}}self.sync();if self.disk.settings.auto_updates{self.stage_update();}},
        Event::UpdateDownloaded(result)=>{self.update_busy=false;self.update_status=match result{Ok(path)=>{self.update_staged=Some(path);self.ready_update_message()},Err(e)=>format!("Download failed: {e}")};self.sync();},
        Event::Ui(Command::UpdateInstall)=>{if updates::store_managed(){self.install_store_update();return;}if !self.update_busy && self.update_staged.is_some() && self.update_release.is_some(){if !self.save_checked(){self.update_status="Update deferred: could not save browser data.".into();self.sync();}else if let (Some(r),Some(path))=(&self.update_release,&self.update_staged){match updates::install_after_exit(r,path,true){Ok(())=>el.exit(),Err(e)=>{self.update_status=format!("Could not start update: {e}");self.sync();}}}}},
        Event::PackageReady(result)=>{self.extension_busy=false;match result{Ok(m)=>{self.extension_pending=Some(m);self.extension_activity="review";self.extension_status.clear();},Err(e)=>{self.extension_activity="error";self.extension_status=e}}self.sync();},
        Event::ExtensionList(result)=>{self.extension_busy=false;match result{Ok(rows)=>{self.extensions=rows.into_iter().filter(|e|!extensions::engine_component(e)||self.disk.extension_manifests.contains_key(&e.id)).collect();self.disk.extension_pins.retain(|id|self.extensions.iter().any(|e|&e.id==id));self.disk.extension_manifests.retain(|id,_|self.extensions.iter().any(|e|&e.id==id));
            for m in self.disk.extension_manifests.values_mut(){if let Ok(current)=extensions::inspect(&m.path){if current.version==m.version&&current.permissions==m.permissions{m.popup=current.popup;m.options=current.options;m.icon=current.icon;}}}
            for t in &mut self.tabs{if let Some(id)=extensions::page_id(&t.data.url){
                if !self.extensions.iter().any(|e|e.id==id&&e.enabled){t.view.take();t.loading=false;t.error=Some("This extension is disabled or removed.".into());}
            }}
            self.save();self.extension_host.take();if self.default_web_themes_off(){return;}},Err(e)=>self.extension_status=e}self.extension_host.take();if self.extension_popup.as_ref().is_some_and(|p|!self.extensions.iter().any(|e|e.id==p.id&&e.enabled)){self.close_extension_popup();}self.layer();self.sync();},
        Event::ExtensionDone(result)=>{self.extension_busy=false;match result{Ok((message,metadata))=>{self.extension_status=message;if let Some((id,m))=metadata{self.extension_activity="installed";if self.disk.bundled_web_themes_id.is_none()&&bundled_extensions::is_bundled(&self.dir,&m){self.disk.bundled_web_themes_id=Some(id.clone());self.extension_status="Velocity Web Themes installed; setting its default to off…".into();}self.disk.extension_manifests.insert(id,m);self.save();}},Err(e)=>{if self.extension_activity=="installing"{self.extension_activity="error";}else if self.extension_activity=="pausing-web-themes"{self.extension_activity="web-themes-pause-failed";}self.extension_status=e}}self.extension_run(extensions::Operation::List);},
        Event::Shortcut(id,generation,key)=>{if self.site_fullscreen.is_some_and(|(a,b,_)|a==id&&b==generation){self.leave_site_fullscreen();if key=="fullscreen"{return;}}if self.detached.get(&id).is_some_and(|d|d.site_fullscreen)&&self.index(id).is_some_and(|i|self.tabs[i].generation==generation){if key=="fullscreen"{if let Some(i)=self.index(id){if let Some(v)=&self.tabs[i].view{let _=v.evaluate_script("if(document.fullscreenElement)document.exitFullscreen().catch(()=>{});");}}self.site_fullscreen_changed(id,generation,false);}return;}if self.detached.contains_key(&id)&&self.index(id).is_some_and(|i|self.tabs[i].generation==generation){match key.as_str(){"close"=>self.close_detached(el,id),"reload"=>self.detached_action(id,DetachedCommand::Reload),"address"=>{if let Some(d)=self.detached.get(&id){let _=d.toolbar.focus();let _=d.toolbar.evaluate_script("window.velocityDetachedFocus && window.velocityDetachedFocus()");}},_=>{}}}else if id==self.active && self.index(id).is_some_and(|i|self.tabs[i].generation==generation){if let Some(c)=&self.chrome{let _=c.focus();let k=serde_json::to_string(&key).unwrap_or_default();let _=c.evaluate_script(&format!("window.velocityShortcut && window.velocityShortcut({k});"));}}},
        Event::LoginFocus(id,generation,source,hint)=>{
            if self.disk.settings.vault_suggestions && self.panel.is_empty() && id==self.active{
                let t=&self.tabs[self.current()];
                if t.generation==generation&&!t.loading&&t.error.is_none(){
                    if let Some(origin)=passwords::https_origin(&source){
                        let matches=t.view.as_ref().and_then(|v|v.url().ok()).and_then(|u|passwords::https_origin(&u)).as_deref()==Some(origin.as_str());
                        if matches&&(hint.is_dismiss()||self.disk.logins.iter().any(|l|l.site==origin)){
                            if let Some(c)=&self.chrome{let site=serde_json::to_string(&origin).unwrap_or_default();let data=serde_json::to_string(&hint).unwrap_or_default();let _=c.evaluate_script(&format!("window.velocityLoginFocus && window.velocityLoginFocus({id},{site},{data});"));}
                        }
                    }
                }
            }
        },
        Event::VaultFilled(id,generation,ok)=>{if id==self.active&&self.index(id).is_some_and(|i|self.tabs[i].generation==generation){self.vault_result(if ok{"Field filled. Review the form before signing in."}else{"No single matching empty sign-in field found. Click the correct field and try again."});}},
        Event::AdSkipResult(request,id,generation,status)=>{if id==self.active&&self.index(id).is_some_and(|i|self.tabs[i].generation==generation){if let Some(c)=&self.chrome{let encoded=serde_json::to_string(status).unwrap_or_default();let _=c.evaluate_script(&format!("window.velocityAdSkipResult && window.velocityAdSkipResult({request},{encoded});"));}}},
        Event::FindResult(request,found)=>{if let Some(c)=&self.chrome {let _=c.evaluate_script(&format!("window.velocityFindResult && window.velocityFindResult({request},{found});"));}},
        Event::Ui(Command::WindowClose)=>self.close_main(el),
        Event::Ui(Command::Exit)=>self.normal_exit(el),
        Event::Usage(usage)=>{if updates::store_managed(){self.poll_store_update();}if self.panel=="mods"{self.refresh_mods(false);}if self.ready&&(updates::store_managed()||updates::repo().is_some())&&self.update_last.is_some_and(|t|t.elapsed()>=Duration::from_secs(900)){self.check_updates();}self.usage=usage;if self.zoom_dirty{self.zoom_dirty=false;self.save();}self.apply_policy();let i=self.current();if self.panel.is_empty()&&self.tabs[i].view.is_none()&&self.tabs[i].error.as_ref().is_some_and(|e|e.starts_with("Live tab budget"))&&self.tabs.iter().filter(|t|t.view.is_some()).count()<LIVE_LIMIT{self.show(false);}let (ads,trackers)=self.filter.counts();
            let home_widget = self.panel.is_empty() && self.tabs[i].data.url == HOME && self.disk.settings.easy.widgets;
            if home_widget || self.panel=="performance"||!self.overlay.is_empty(){if let Some(v)=&self.chrome{let d=serde_json::json!({"usage":usage,"ads":ads,"trackers":trackers,"filter_errors":self.filter_errors});let _=v.evaluate_script(&format!("window.velocityUsage && window.velocityUsage({d});"));}}},
        Event::SleepProbe(id,generation,epoch,url,manual,safe)=>self.finish_probe(id,generation,epoch,url,manual,safe),
        Event::YouTubeProbe(id,generation,epoch,url,seconds)=>self.finish_youtube_probe(id,generation,epoch,url,seconds),
        Event::YouTubeSwitch(id,generation,epoch,url,position)=>self.finish_youtube_switch(id,generation,epoch,url,position),
        Event::SuspendDone(id,generation)=>{if let Some(i)=self.index(id){let t=&mut self.tabs[i];if t.generation==generation {t.pending=false;if let Some(v)=&t.view {if t.downloads.get()>0 || id==self.active || self.detached.contains_key(&id) || t.data.pinned || t.audio || recently_audible(t.last_audio) || !control::quiet(v) || self.disk.settings.control.sleep_minutes==0{control::resume(v);t.sleeping=false;}else{t.sleeping=control::suspended(v);}}}}self.sync();},
        Event::Ui(c)=>self.action(c),
        Event::Suggestions(id, query, suggestions)=>{if (self.omnibox || (self.panel.is_empty() && self.tabs[self.current()].data.url==HOME)) && self.disk.settings.online_suggestions && self.disk.settings.search=="google" {if let Some(c)=&self.chrome {let payload=serde_json::json!({"id":id,"query":query,"items":suggestions});let _=c.evaluate_script(&format!("window.velocitySuggestions && window.velocitySuggestions({payload});"));}}},
        Event::StartupPage(id)=>{
            // Never restore a stale tab if the user has already navigated elsewhere.
            if self.ready&&self.active==id&&self.panel.is_empty()&&!internal(&self.tabs[self.current()].data.url)&&self.tabs[self.current()].view.is_none(){self.show(false);}
        },
        Event::RefreshViewport=>{self.resize();if let Some(w)=&self.window{log_fullscreen_geometry(&self.dir,w);}for (&id,d) in &self.detached{self.resize_detached(id);log_fullscreen_geometry(&self.dir,&d.window);}},
        Event::SaveSession=>{self.session_save_pending=false;self.save();},
        Event::StartupMaintenance=>{
            // Normal exit still saves immediately.
            if self.ready{self.save();if !matches!(self.panel.as_str(),"setup"|"settings"){self.scan_profiles(false);}control::monitor(self.proxy.clone());if self.update_last.is_none(){self.check_updates();}if !self.install_bundled_web_themes()&&(!self.disk.extension_pins.is_empty()||!self.disk.extension_manifests.is_empty()||self.disk.bundled_web_themes_id.is_some()&&!self.disk.bundled_web_themes_opt_in_ready)&&!self.extension_busy&&self.extensions.is_empty(){self.extension_run(extensions::Operation::List);}}
        },
        Event::ProfilesDetected(profiles)=>{
            self.source_profiles=profiles;self.profiles_busy=false;
            if self.profiles_refresh_notice&&matches!(self.panel.as_str(),"settings"|"setup"){self.notice="Browser profiles refreshed.".into();}
            self.profiles_refresh_notice=false;
            if matches!(self.panel.as_str(),"settings"|"setup"){self.sync();}
        },
        Event::NavigationChanged(id,generation,same_document)=>self.refresh_navigation(id,generation,same_document),
        Event::ShellLoaded=>{self.wallpaper_focus_sent.set(None);startup_log(&self.dir,"Interface navigation completed");if let Some(c)=&self.chrome { let _=c.evaluate_script("window.velocityHandshake && window.velocityHandshake();"); }},
        Event::ShellTimeout=>{if !self.presented {startup_log(&self.dir,"Interface did not finish initial rendering within 8 seconds");if let Some(w)=&self.window {w.set_decorations(true);w.set_title("Velocity - interface not ready (see startup.log)");w.set_visible(true);}}},
        Event::ShellError(msg)=>{startup_log(&self.dir,&format!("Interface JavaScript error: {msg}"));if !self.presented{if let Some(w)=&self.window{w.set_decorations(true);w.set_visible(true);}}},
        Event::SpotifyChanged(id)=>{
            if self.spotify.as_ref().is_some_and(|d|d.id==id){self.sync();}
        }
        Event::SpotifyExternal(id,url)=>{
            if self.spotify.as_ref().is_some_and(|d|d.id==id&&d.expanded) && self.spotify_visible()
                && url.starts_with("https://") && allowed(&url) {
                self.new_tab(url); self.schedule_session_save();
            }
        }
        Event::Popup(id,generation,u)=>{if self.index(id).is_some_and(|i|self.tabs[i].generation==generation && self.tabs[i].view.is_some()){if self.main_hidden{self.main_hidden=false;if let Some(w)=&self.window{w.set_visible(true);}}self.new_tab(u);self.save();self.sync();}},
        Event::Title(id,generation,title)=>{if let Some(i)=self.index(id){if self.tabs[i].view.is_some()&&self.tabs[i].generation==generation&&!title.trim().is_empty(){self.tabs[i].data.title=title.chars().take(300).collect();let d=&self.tabs[i].data;if let Some(h)=self.disk.history.iter_mut().find(|h|h.url==d.url){h.title=d.title.clone();}self.save();self.sync();}}},
        Event::Loaded(id,generation,done,url)=>{if url=="about:blank" {if done{if let Some(i)=self.index(id){if self.tabs[i].generation==generation&&!self.tabs[i].loading&&self.tabs[i].view.as_ref().and_then(|v|v.url().ok()).as_deref()==Some("about:blank"){if id==self.active{self.navigate(HOME);}else if self.tabs[i].downloads.get()==0{let pin=self.tabs[i].data.pinned;let group=self.tabs[i].data.group.clone();self.tabs[i]=Tab::new(id,SavedTab::home());self.tabs[i].data.pinned=pin;self.tabs[i].data.group=group;self.save();self.sync();}}}}return;}if let Some(i)=self.index(id){if self.tabs[i].view.is_none()||self.tabs[i].generation!=generation{return;}if let Some(v)=self.tabs[i].view.as_ref().filter(|_|allowed(&url)) {let _=v.evaluate_script(&media_controls(&self.disk.settings,&url));
                if done {
                    if let Some(script)=youtube::recovery_script(&url,self.tabs[i].youtube_watch.as_deref()) {
                        let _=v.evaluate_script(&script);
                    }
                }
            }if !done{self.tabs[i].navigation_epoch=self.tabs[i].navigation_epoch.wrapping_add(1);self.tabs[i].last_probe=None;}self.tabs[i].loading=!done;if allowed(&url){if web_origin(&self.tabs[i].data.url)!=web_origin(&url){self.tabs[i].zoom=web_origin(&url).and_then(|o|self.disk.zoom_sites.get(&o).copied()).unwrap_or(100);}if self.tabs[i].favicon_origin!=web_origin(&url){self.tabs[i].favicon=None;self.tabs[i].favicon_origin=None;}self.tabs[i].data.url=url.clone();}if done{if let Some(v)=&self.tabs[i].view{let _=v.set_background_color((255,255,255,255));let _=v.zoom(f64::from(self.tabs[i].zoom)/100.);let _=control::request_favicon(v,self.proxy.clone(),id,generation);}if let Some((back,forward))=self.tabs[i].view.as_ref().map(|v|(v.can_go_back().unwrap_or(false),v.can_go_forward().unwrap_or(false))){self.tabs[i].back=back;self.tabs[i].forward=forward;}if allowed(&url){let title=self.tabs[i].data.title.clone();self.disk.history.retain(|h|h.url!=url);self.disk.history.insert(0,Entry{url,title});}}if done{self.schedule_session_save();}self.sync();}},
    }}
}
fn main(){
    let _=STARTED.set(Instant::now());
    let mut url=std::env::args_os().skip(1).filter_map(|a|a.into_string().ok()).find_map(|a|instance::external_url(&a));
    // Keep the per-profile lock until the event loop and all webviews are dropped.
    #[cfg(windows)]
    let _instance_lock=match instance::acquire(&data_dir(),url.as_deref()){
        Ok(Some((file,queued)))=>{if queued{url=None;}file},
        Ok(None)=>return,
        Err(e)=>{startup_log(&data_dir(),&format!("Could not open Velocity profile: {e}"));return;}
    };
    let el=EventLoop::<Event>::with_user_event().build().expect("event loop");
    el.set_control_flow(ControlFlow::Wait);
    let mut app=App::new(el.create_proxy());
    if let Some(url)=url {
        if app.tabs.len()<200 {
            app.active=app.insert(SavedTab{title:url.clone(),url,pinned:false,group:None});
        }else{
            let i=app.current();
            app.tabs[i].data=SavedTab{title:url.clone(),url,pinned:false,group:None};
        }
        app.panel.clear();
    }
    #[cfg(windows)] {
        let proxy=el.create_proxy();let dir=app.dir.clone();
        std::thread::spawn(move||loop{
            if instance::pending(&dir) && proxy.send_event(Event::ExternalLaunchPending).is_err(){break;}
            control::schedule_download_poll(&proxy);
            if proxy.send_event(Event::WallpaperFocusPoll).is_err(){break;}
            if proxy.send_event(Event::PollSkip).is_err(){break;}
            std::thread::sleep(Duration::from_millis(350));
        });
    }
    el.run_app(&mut app).expect("event loop failed");
}

#[cfg(test)] mod tests {use super::*;#[test]fn address(){assert_eq!(target("example.com","google").unwrap(),"https://example.com/");assert!(target("hello world","duck").unwrap().contains("hello+world"));assert_eq!(target("hello world","brave").unwrap(),"https://search.brave.com/search?q=hello+world");assert!(!allowed("file:///C:/secret"));assert!(!allowed("javascript:alert(1)"));assert_eq!(target(HOME,"google").unwrap(),HOME);}}

#[cfg(test)]
mod cursor_settings_tests {
    use super::*;
    #[test]
    fn legacy_profile_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"accent":"green"}"#).unwrap();
        assert!(!settings.easy.compact);assert!(settings.cursor_glow);
        assert_eq!(settings.cursor_glow_size, 110);
        let settings: Settings = serde_json::from_str(r#"{"cursor_glow":false,"cursor_glow_size":180}"#).unwrap();
        assert!(!settings.cursor_glow);
        assert_eq!(settings.cursor_glow_size, 180);
    }
    #[test]
    fn frame_appearance_round_trip() {
        let mut old:Settings=serde_json::from_str(r#"{"accent":"blue"}"#).unwrap();
        assert_eq!(old.frame_theme,"frost");assert!(old.ui_animations);
        for theme in ["classic","frost","midnight","aurora","satin","clean","obsidian","nebula","inferno","deep-ocean","emerald","titanium","amethyst","solar"] {
            assert!(valid_frame_theme(theme));
            old.frame_theme=theme.into();old.ui_animations=false;
            let mut saved:Settings=serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
            saved.normalize_appearance();assert_eq!(saved.frame_theme,theme);assert!(!saved.ui_animations);
            assert_eq!(saved.accent,"blue");
        }
        old.frame_colour=Some("#6038af".into());old.frame_radius=Some(12);let mut saved:Settings=serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();saved.normalize_appearance();assert_eq!(saved.frame_colour.as_deref(),Some("#6038af"));assert_eq!(saved.frame_radius,Some(12));
        old.frame_colour=Some("invalid".into());old.frame_radius=Some(99);old.frame_theme="unknown".into();old.normalize_appearance();assert!(old.frame_colour.is_none()&&old.frame_radius.is_none());assert_eq!(old.frame_theme,"frost");
        assert!(!valid_frame_theme("url(https://example.com)"));
        assert!(matches!(serde_json::from_str::<Command>(r#"{"cmd":"frame_appearance","theme":"frost","animations":false}"#).unwrap(), Command::FrameAppearance{theme,animations:false,..} if theme=="frost"));
    }
    #[test]
    fn settings_route_is_local() {
        assert!(internal(SETTINGS_URL));
        assert!(!allowed(SETTINGS_URL));
        assert_eq!(base_panel(SETTINGS_URL), "settings");
        assert!(base_panel("https://example.com/").is_empty());
    }
}

#[cfg(test)] mod onboarding_tests { use super::*; #[test] fn local_setup_route(){assert!(internal(SETUP_URL));assert!(!allowed(SETUP_URL));assert_eq!(base_panel(SETUP_URL),"setup");} #[test] fn legacy_and_new_setup_state(){let old:Disk=serde_json::from_str("{}").unwrap();assert_eq!(old.setup_completed,None);let mut new=Disk::default();new.setup_completed=Some(false);let round:Disk=serde_json::from_str(&serde_json::to_string(&new).unwrap()).unwrap();assert_eq!(round.setup_completed,Some(false));}}

#[cfg(test)] mod migration_save_tests {
    use super::*;
    #[test] fn profile_round_trip_keeps_entries(){
        let dir=std::env::temp_dir().join(format!("velocity-state-{}",uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let mut disk=Disk::default();
        disk.bookmarks.push(Entry{title:"Existing bookmark".into(),url:"https://example.com/".into()});
        write_profile(&dir,&disk).unwrap();
        disk.history.push(Entry{title:"Imported history".into(),url:"https://example.org/".into()});
        write_profile(&dir,&disk).unwrap();
        let saved:Disk=serde_json::from_slice(&fs::read(dir.join("state.json")).unwrap()).unwrap();
        assert_eq!(saved.bookmarks.len(),1);assert_eq!(saved.history.len(),1);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)] mod speed_dial_tests{use super::*;#[test] fn defaults_and_empty_are_distinct(){let old:Disk=serde_json::from_str("{}").unwrap();assert!(old.speed_dials.is_none());assert_eq!(default_dials().len(),6);let empty:Disk=serde_json::from_str(r#"{"speed_dials":[]}"#).unwrap();assert_eq!(empty.speed_dials.unwrap().len(),0);}#[test]fn validates_links_and_colour(){assert_eq!(dial_values("Example","example.com","#FF0000").unwrap().1,"https://example.com/");assert!(dial_values("bad","javascript://example.com","#ff0000").is_err());assert!(dial_values("bad","https://user:secret@example.com","#ff0000").is_err());assert!(dial_values("bad","example.com","#💚💚").is_err());}}

#[cfg(test)]
mod branding_tests {
    use super::*;
    #[test] fn windows_icon_frames_have_transparent_corners() {
        let ico=include_bytes!("../assets/velocity.ico");
        let u16le=|offset:usize| u16::from_le_bytes(ico[offset..offset+2].try_into().unwrap()) as usize;
        let u32le=|offset:usize| u32::from_le_bytes(ico[offset..offset+4].try_into().unwrap()) as usize;
        assert_eq!(u16le(2),1);
        let mut tested=0;
        for frame in 0..u16le(4) {
            let entry=6+frame*16;
            let size=ico[entry] as usize;
            if ![16,24,32,48,64].contains(&size){continue;}
            let offset=u32le(entry+12);
            assert_eq!(u32le(offset),40);
            assert_eq!(u16le(offset+14),32);
            for (x,y) in [(0,0),(size-1,0),(0,size-1),(size-1,size-1)] {
                assert_eq!(ico[offset+40+(y*size+x)*4+3],0,"nontransparent icon corner at {size}px");
                let mask=offset+40+size*size*4+y*((size+31)/32*4)+x/8;
                assert_ne!(ico[mask] & (128>>(x%8)),0,"missing transparent AND mask at {size}px");
            }
            tested+=1;
        }
        assert_eq!(tested,5);
    }
    #[cfg(windows)]
    #[test] fn embedded_native_icon_loads() {
        assert!(application_icon().is_some(),"Windows could not load the compiled icon resource");
    }
    #[test] fn transparent_brand_assets_are_embedded() {
        assert!(BRAND_PNG.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_eq!(include_bytes!("../assets/velocity.rgba").len(),64*64*4);
        assert_eq!(include_bytes!("../assets/velocity.rgba")[3],0);
        assert!(branded_html(SHELL).contains("data:image/png;base64,iVBOR"));
        assert!(branded_html(DETACHED_HTML).contains("data:image/png;base64,iVBOR"));
        assert!(!branded_html(SHELL).contains("__VELOCITY_LOGO_DATA__"));
    }
}

#[cfg(test)]
mod media_customisation_tests {use super::*;
    #[test]
    fn start_layout_round_trip(){
        let mut easy:Easy=serde_json::from_str("{}").unwrap();
        assert_eq!(easy.tab_alignment,"centre");
        easy.tab_alignment="right".into();
        assert!(easy.layout.is_empty() && !easy.hide_bean && easy.docks.iter().all(Vec::is_empty));
        easy.layout.insert("home_search".into(),[420,210,130]);
        easy.docks[1].push("0-github".into());
        let loaded:Easy=serde_json::from_str(&serde_json::to_string(&easy).unwrap()).unwrap();
        assert_eq!(loaded.tab_alignment,"right");
        assert_eq!(loaded.layout,easy.layout);
        assert_eq!(loaded.docks,easy.docks);
    }
    #[test]fn old_profiles_keep_defaults(){let easy:Easy=serde_json::from_str("{}").unwrap();assert!(easy.home_brand&&easy.home_search&&easy.home_bookmarks);assert_eq!(easy.wallpaper_dim,35);let d:Disk=serde_json::from_str("{}").unwrap();assert!(d.favicons.is_empty());assert!(d.settings.wallpaper_image.is_none());}#[test]fn recent_audio_guard(){assert!(recently_audible(Some(Instant::now())));assert!(!recently_audible(None));}}

#[cfg(test)]
mod same_document_history_tests {
    use super::*;
    #[test] fn youtube_video_and_shorts_routes(){
        let home="https://www.youtube.com/";
        let video="https://www.youtube.com/watch?v=example";
        let shorts="https://www.youtube.com/shorts/example";
        assert!(same_document_change(home,video,false));
        assert!(same_document_change(video,home,false));
        assert!(same_document_change(home,shorts,false));
        assert!(same_document_change(shorts,"https://www.youtube.com/shorts/next",false));
        assert!(same_document_change(shorts,home,false));
    }
    #[test] fn ignores_duplicate_loading_and_invalid_sources(){
        let home="https://www.youtube.com/";
        assert!(!same_document_change(home,home,false));
        assert!(!same_document_change(home,"https://www.youtube.com/watch?v=example",true));
        assert!(!same_document_change(home,"about:blank",false));
        assert!(!same_document_change(home,"https://example.org/",false));
        assert!(!same_document_change(HOME,home,false));
    }
}

#[cfg(test)]
mod tab_group_tests{
    use super::*;
    #[test]fn old_profiles_still_load(){let t:SavedTab=serde_json::from_str(r#"{"url":"velocity://newtab","title":"New tab","pinned":false}"#).unwrap();assert!(t.group.is_none());}
    #[test]fn group_persists_and_validates(){let mut t=SavedTab::home();let mut g=TabGroup{id:uuid::Uuid::new_v4().to_string(),name:"  Work  ".into(),colour:"blue".into(),collapsed:true};g.sanitize();assert!(g.valid());assert_eq!(g.name,"Work");t.group=Some(g.clone());let copy:SavedTab=serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();assert_eq!(copy.group,Some(g));assert_eq!(group_colour("bad"),"red");assert_eq!(group_name(" "), "Group");assert_eq!(group_name(&"a".repeat(60)).len(),40);}
}

#[cfg(test)]
mod close_new_tab_tests{
    use super::*;
    #[test]fn only_empty_start_pages_are_disposable(){
        let mut t=Tab::new(1,SavedTab::home());
        assert!(disposable_new_tab(&t,false,false));
        assert!(!disposable_new_tab(&t,true,false));
        assert!(!disposable_new_tab(&t,false,true));
        t.data.pinned=true;assert!(!disposable_new_tab(&t,false,false));t.data.pinned=false;
        t.loading=true;assert!(!disposable_new_tab(&t,false,false));t.loading=false;
        t.downloads.set(1);assert!(!disposable_new_tab(&t,false,false));t.downloads.set(0);
        for url in [SETTINGS_URL,SETUP_URL,MODS_URL,"https://www.youtube.com/watch?v=example","https://example.com/"]{
            t.data.url=url.into();assert!(!disposable_new_tab(&t,false,false));
        }
        t.data.url=HOME.into();t.data.group=Some(TabGroup{id:uuid::Uuid::new_v4().to_string(),name:"Work".into(),colour:"blue".into(),collapsed:true});
        assert!(disposable_new_tab(&t,false,false));
    }
}

#[cfg(test)]mod window_frame_tests{use super::*;#[test]fn validates_resize_directions(){for edge in ["n","ne","e","se","s","sw","w","nw"]{assert!(frame_direction(edge).is_some());}assert!(frame_direction("invalid").is_none());}}

#[cfg(test)]
mod cad_tests {
    use super::*;

    #[test]
    fn cad_is_local_and_onshape_is_a_website() {
        assert!(internal(CAD_URL));
        assert!(!allowed(CAD_URL));
        assert_eq!(base_panel(CAD_URL), "cad");
        assert!(!internal(ONSHAPE_URL));
        assert!(allowed(ONSHAPE_URL));
        assert_eq!(web_origin(ONSHAPE_URL).as_deref(), Some("https://cad.onshape.com"));
        assert_ne!(web_origin("https://cad.onshape.com.example.org").as_deref(), web_origin(ONSHAPE_URL).as_deref());
    }

    #[test]
    fn shell_includes_the_local_modeller() {
        let page = branded_html(SHELL);
        assert!(page.contains("function velocityCad("));
        assert!(page.contains("function velocitySolid("));
        assert!(page.contains("function velocityViewport("));
        assert!(!page.contains("/*__VELOCITY_CAD__*/"));
        assert!(data_dir().ends_with("VelocityBrowser"));
    }
}


#[cfg(test)] mod download_history_tests {
    use super::*;
    fn row(id:usize,status:&str)->DownloadRow{
        DownloadRow{id:id.to_string(),url:String::new(),path:String::new(),status:status.into(),received:0,total:0}
    }
    #[test]fn history_limit_preserves_active_and_paused(){
        let mut rows=(0..201).map(|i|row(i,"Completed")).collect::<Vec<_>>();
        rows.push(row(201,"Downloading"));rows.push(row(202,"Paused"));
        trim_download_history(&mut rows);assert_eq!(rows.len(),202);assert!(rows.iter().any(|d|d.id=="202"));
        rows.retain(DownloadRow::active);assert_eq!(rows.len(),2);
    }
}




#[cfg(test)]
mod velmods_tests {
    use super::*;
    fn pack(id:&str,colour:&str)->local_mods::LocalMod{local_mods::LocalMod{id:id.into(),source_id:"test-wallpaper".into(),name:"Test wallpaper".into(),accent:colour.into(),note:"Local test".into(),tag:"Nature".into(),tone:330,remote:None}}
    #[test] fn legacy_settings_and_local_route() {
        let mut legacy:Settings=serde_json::from_str(r##"{"accent":"#ff385c","easy":{"appearance":"light"},"mods":{"installed":["blockhaven"],"active":"blockhaven","base_accent":"purple","wallpaper":false}}"##).unwrap();
        legacy.normalize_appearance();assert_eq!(legacy.accent,"purple");assert!(legacy.easy.home_mods);assert!(legacy.mods.installed.is_empty());assert!(legacy.mods.active.is_none());assert!(!legacy.mods.sound);
        assert!(internal(MODS_URL));assert!(!allowed(MODS_URL));assert_eq!(base_panel(MODS_URL),"mods");
    }
    #[test] fn validated_colour_and_pack_lifecycle(){
        let mut s=Settings::default();let a=uuid::Uuid::new_v4().to_string();let b=uuid::Uuid::new_v4().to_string();
        s.mods.catalogue=vec![pack(&a,"#23d5a1"),pack(&b,"#b58aff")];
        assert!(valid_accent("#a1B2cf"));assert!(!valid_accent("#fff"));assert!(!valid_accent("url(x)"));assert!(!valid_accent("💚"));
        s.set_accent("#107Fca");s.wallpaper_image=Some("saved-personal.gif".into());
        s.mods.wallpaper=false;s.activate_mod("unknown");assert!(s.mods.installed.is_empty());
        s.activate_mod(&a);assert_eq!(&s.accent,"#23d5a1");assert!(s.mods.wallpaper);assert_eq!(s.wallpaper_image.as_deref(),Some("saved-personal.gif"));
        s.activate_mod(&b);assert_eq!(s.mods.installed.len(),2);
        s.deactivate_mod();assert_eq!(&s.accent,"#107fca");assert_eq!(s.mods.installed.len(),2);
        s.activate_mod(&b);s.set_accent("#ffcc00");s.remove_mod(&b);
        assert_eq!(&s.accent,"#ffcc00");assert!(s.mods.active.is_none());
        s.activate_mod(&a);let mut saved:Settings=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        saved.normalize_appearance();assert_eq!(saved.mods.active.as_deref(),Some(a.as_str()));saved.remove_mod(&a);assert_eq!(saved.accent,"#ffcc00");assert_eq!(saved.wallpaper_image.as_deref(),Some("saved-personal.gif"));
    }
}
