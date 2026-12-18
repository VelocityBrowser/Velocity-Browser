//! Native WebView2 extensions in the website profile only. No page IPC or shell access.
use serde::{Deserialize,Serialize};
use std::path::{Path,PathBuf};
use winit::event_loop::EventLoopProxy;
use crate::Event;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Info {pub id:String,pub name:String,pub enabled:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct Manifest {pub name:String,pub version:String,pub permissions:Vec<String>,pub path:PathBuf,
    #[serde(default)] pub popup:Option<String>,#[serde(default)] pub options:Option<String>,#[serde(default)] pub icon:Option<String>}
// WebView2 adds its own components to the profile list. They are not
// user-installed Chrome extensions; don't offer controls for them.
pub fn engine_component(info:&Info)->bool{
    info.id=="mhjfbmdgcfjbbpaeojofohoefgiehjai"||
    info.name.eq_ignore_ascii_case("Microsoft Edge PDF Viewer")||
    info.name.eq_ignore_ascii_case("Microsoft Clipboard Extension")
}
pub fn valid_id(s:&str)->bool{s.len()==32&&s.bytes().all(|b|(b'a'..=b'p').contains(&b))}
pub fn page_id(value:&str)->Option<String>{
    let u=url::Url::parse(value).ok()?;
    let host=u.host_str()?;
    (u.scheme()=="chrome-extension"&&valid_id(host)&&u.username().is_empty()&&u.password().is_none()&&u.port().is_none()).then(||host.to_string())
}
// Accept only declared local HTML files inside the reviewed extension root.
fn html_entry(root:&Path,value:&serde_json::Value)->Option<String>{
    let entry=value.as_str()?.trim_start_matches('/');
    if entry.is_empty()||entry.len()>512||entry.chars().any(|c|c.is_control()||matches!(c,'\\'|':'|'?'|'#'|'%'))||
        entry.split('/').any(|p|p.is_empty()||p=="."||p==".."){return None;}
    let path=Path::new(entry);
    if !path.extension().and_then(|x|x.to_str()).is_some_and(|x|x.eq_ignore_ascii_case("html")||x.eq_ignore_ascii_case("htm")){return None;}
    let base=root.canonicalize().ok()?;let file=root.join(path).canonicalize().ok()?;
    if !file.starts_with(base)||!file.is_file(){return None;}
    Some(entry.to_owned())
}
pub fn page_url(id:&str,m:&Manifest,options:bool)->Option<String>{
    if !valid_id(id){return None;}
    let path=if options{m.options.as_ref()}else{m.popup.as_ref().or(m.options.as_ref())}?;
    let checked=html_entry(&m.path,&serde_json::Value::String(path.clone()))?;
    let mut u=url::Url::parse(&format!("chrome-extension://{id}/")).ok()?;
    {let mut segments=u.path_segments_mut().ok()?;segments.pop_if_empty();for piece in checked.split('/'){segments.push(piece);}}
    Some(u.into())
}
// Only use small, actual raster icons from the installed extension folder.
// Never run extension-supplied HTML/SVG in the privileged browser shell.
fn icon_data(root:&Path,v:&serde_json::Value)->Option<String>{
    use base64::Engine;
    let select=|value:&serde_json::Value|->Option<String>{
        if let Some(path)=value.as_str(){return Some(path.into());}
        value.as_object()?.iter().filter_map(|(k,v)|Some((k.parse::<u32>().ok()?,v.as_str()?)))
            .min_by_key(|(size,_)|size.abs_diff(48)).map(|(_,path)|path.to_string())
    };
    let relative=select(&v["action"]["default_icon"]).or_else(||select(&v["icons"]))?;
    if relative.len()>512{return None;}
    let path=Path::new(&relative);if path.components().any(|p|!matches!(p,std::path::Component::Normal(_))){return None;}
    let base=root.canonicalize().ok()?;let file=base.join(path).canonicalize().ok()?;
    if !file.starts_with(&base)||!file.is_file()||std::fs::metadata(&file).ok()?.len()>131072{return None;}
    let bytes=std::fs::read(file).ok()?;
    if bytes.len()>131072||bytes.len()<24||&bytes[..8]!=b"\x89PNG\r\n\x1a\n"||&bytes[12..16]!=b"IHDR"{return None;}
    let w=u32::from_be_bytes(bytes[16..20].try_into().ok()?);let h=u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    if !(1..=512).contains(&w)||!(1..=512).contains(&h){return None;}
    Some(format!("data:image/png;base64,{}",base64::engine::general_purpose::STANDARD.encode(bytes)))
}
pub fn inspect(path:&Path)->Result<Manifest,String>{
    let path=std::path::absolute(path).map_err(|e|e.to_string())?;
    let file=path.join("manifest.json");
    if std::fs::metadata(&file).map_err(|_|"Select the folder containing manifest.json".to_string())?.len()>1024*1024{return Err("Manifest is too large".into());}
    let v:serde_json::Value=serde_json::from_slice(&std::fs::read(file).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    if v["manifest_version"].as_u64()!=Some(3){return Err("This build accepts Manifest V3 extensions only.".into());}
    let name=v["name"].as_str().filter(|s|!s.is_empty()).ok_or("Missing extension name")?.to_owned();
    let version=v["version"].as_str().ok_or("Missing extension version")?.to_owned();
    let mut permissions=Vec::new();
    for key in ["permissions","host_permissions","optional_permissions","optional_host_permissions"]{if let Some(a)=v[key].as_array(){for p in a.iter().filter_map(|x|x.as_str()){permissions.push(format!("{key}: {p}"));}}}
    if let Some(scripts)=v["content_scripts"].as_array(){for s in scripts{if let Some(a)=s["matches"].as_array(){for p in a.iter().filter_map(|x|x.as_str()){permissions.push(format!("Content script: {p}"));}}}}
    let popup=html_entry(&path,&v["action"]["default_popup"]);
    let options=html_entry(&path,&v["options_ui"]["page"]).or_else(||html_entry(&path,&v["options_page"]));
    let icon=icon_data(&path,&v);
    Ok(Manifest{name,version,permissions,path,popup,options,icon})
}
#[derive(Clone,Debug)]pub enum Operation {List,Install(Manifest),Enable(String,bool),Remove(String)}
#[cfg(windows)] pub fn choose()->Option<PathBuf>{rfd::FileDialog::new().set_title("Select unpacked Chrome extension folder").pick_folder()}
#[cfg(not(windows))] pub fn choose()->Option<PathBuf>{None}
#[cfg(windows)] mod native {
    use super::*;
    use wry::{WebView,WebViewExtWindows};
    use windows::core::{Interface,PCWSTR,PWSTR,HSTRING};
    use webview2_com::{Microsoft::Web::WebView2::Win32::*,ProfileGetBrowserExtensionsCompletedHandler,ProfileAddBrowserExtensionCompletedHandler,BrowserExtensionEnableCompletedHandler,BrowserExtensionRemoveCompletedHandler,FocusChangedEventHandler,AcceleratorKeyPressedEventHandler,WindowCloseRequestedEventHandler,take_pwstr};
    unsafe fn info(e:&ICoreWebView2BrowserExtension)->windows::core::Result<Info>{let mut raw=PWSTR::null();e.Id(&mut raw)?;let id=take_pwstr(raw);let mut raw=PWSTR::null();e.Name(&mut raw)?;let name=take_pwstr(raw);let mut enabled=Default::default();e.IsEnabled(&mut enabled)?;Ok(Info{id,name,enabled:enabled.as_bool()})}
    fn done(p:&EventLoopProxy<Event>, result:Result<(String,Option<(String,Manifest)>),String>){let _=p.send_event(Event::ExtensionDone(result));}
    pub fn runtime_version(view:&WebView)->Option<String>{unsafe{
        let mut raw=PWSTR::null();
        view.environment().BrowserVersionString(&mut raw).ok()?;
        let version=take_pwstr(raw);
        version.split_whitespace().next().map(str::to_owned)
    }}
    pub fn available_runtime_version()->Option<String>{unsafe{
        let mut raw=PWSTR::null();
        GetAvailableCoreWebView2BrowserVersionString(PCWSTR::null(),&mut raw).ok()?;
        take_pwstr(raw).split_whitespace().next().map(str::to_owned)
    }}
    pub fn popup_events(view:&WebView,p:EventLoopProxy<Event>,token:u64)->windows::core::Result<()> {unsafe{
        // A short focus grace period lets a click on the same toolbar action
        // toggle the existing popup instead of closing it and opening it again.
        use std::sync::{Arc,atomic::{AtomicBool,Ordering}};
        let focused=Arc::new(AtomicBool::new(false));let gain=focused.clone();
        let got=FocusChangedEventHandler::create(Box::new(move |_,_|{gain.store(true,Ordering::Release);Ok(())}));
        let mut registration=0i64;view.controller().add_GotFocus(&got,&mut registration)?;
        let close=p.clone();
        let lost=FocusChangedEventHandler::create(Box::new(move |_,_|{
            focused.store(false,Ordering::Release);let focus=focused.clone();let proxy=close.clone();
            std::thread::spawn(move||{std::thread::sleep(std::time::Duration::from_millis(130));if !focus.load(Ordering::Acquire){let _=proxy.send_event(Event::ExtensionPopupDismiss(token));}});
            Ok(())
        }));
        view.controller().add_LostFocus(&lost,&mut registration)?;
        let close=p.clone();
        let keys=AcceleratorKeyPressedEventHandler::create(Box::new(move |_,args|{
            let Some(args)=args else{return Ok(())};
            let mut key=0u32;let mut kind=Default::default();args.VirtualKey(&mut key)?;args.KeyEventKind(&mut kind)?;
            if key==0x1b&&kind==COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN{
                args.SetHandled(true)?;let _=close.send_event(Event::ExtensionPopupDismiss(token));
            }Ok(())
        }));
        view.controller().add_AcceleratorKeyPressed(&keys,&mut registration)?;
        let close=WindowCloseRequestedEventHandler::create(Box::new(move |_,_|{let _=p.send_event(Event::ExtensionPopupDismiss(token));Ok(())}));
        view.webview().add_WindowCloseRequested(&close,&mut registration)?;
        Ok(())
    }}
    fn install_error(e:windows::core::Error)->String{
        let explanation=match e.code().0 as u32{
            0x80070032=>"Extensions are disabled in the WebView2 runtime. Close all Velocity windows and update or repair WebView2.",
            0x80070002=>"The extension manifest or package files could not be loaded.",
            0x80070005=>"The extension contains an unsupported or reserved file, or access was denied.",
            _=>"WebView2 could not load this extension. It may use an unsupported API or manifest feature.",
        };
        format!("{explanation} ({e})")
    }
    pub fn run(view:&WebView,op:Operation,p:EventLoopProxy<Event>)->Result<(),String>{unsafe{
        let profile=view.webview().cast::<ICoreWebView2_13>().and_then(|w|w.Profile()).and_then(|x|x.cast::<ICoreWebView2Profile7>()).map_err(|e|format!("Extensions require an updated WebView2 Runtime: {e}"))?;
        if let Operation::Install(m)=op{
            let path=HSTRING::from(m.path.as_os_str());
            let handler=ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |status,ext|{
                let r=(||{status.map_err(install_error)?;let e=ext.ok_or("No extension returned")?;let i=info(&e).map_err(|e|e.to_string())?;Ok((format!("Installed {}",i.name),Some((i.id,m))))})();done(&p,r);Ok(())
            }));return profile.AddBrowserExtension(&path,&handler).map_err(install_error);
        }
        let handler=ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |status,list|{
            let result=(||->Result<(),String>{status.map_err(|e|e.to_string())?;let list=list.ok_or("No extension list returned")?;let mut count=0;list.Count(&mut count).map_err(|e|e.to_string())?;let mut rows=Vec::new();
                for n in 0..count {let ext=list.GetValueAtIndex(n).map_err(|e|e.to_string())?;let i=info(&ext).map_err(|e|e.to_string())?;
                    match &op{
                        Operation::Enable(id,enabled) if id==&i.id=>{let p2=p.clone();let message=if *enabled{"Extension enabled"}else{"Extension disabled"};let h=BrowserExtensionEnableCompletedHandler::create(Box::new(move |status|{done(&p2,status.map(|_|(message.into(),None)).map_err(|e|e.to_string()));Ok(())}));ext.Enable(*enabled,&h).map_err(|e|e.to_string())?;return Ok(());},
                        Operation::Remove(id) if id==&i.id=>{let p2=p.clone();let h=BrowserExtensionRemoveCompletedHandler::create(Box::new(move |status|{done(&p2,status.map(|_|("Extension removed".into(),None)).map_err(|e|e.to_string()));Ok(())}));ext.Remove(&h).map_err(|e|e.to_string())?;return Ok(());},_=>{}
                    }rows.push(i);
                }
                if matches!(op,Operation::List){let _=p.send_event(Event::ExtensionList(Ok(rows)));Ok(())}else{Err("Extension not found".into())}
            })();if let Err(e)=result{if matches!(op,Operation::List){let _=p.send_event(Event::ExtensionList(Err(e)));}else{done(&p,Err(e));}}Ok(())
        }));profile.GetBrowserExtensions(&handler).map_err(|e|e.to_string())
    }}
}
#[cfg(windows)]pub use native::{run,runtime_version,available_runtime_version,popup_events};
#[cfg(not(windows))]pub fn runtime_version(_: &wry::WebView)->Option<String>{None}
#[cfg(not(windows))]pub fn available_runtime_version()->Option<String>{None}
#[cfg(not(windows))]pub fn run(_: &wry::WebView,_:Operation,_:EventLoopProxy<Event>)->Result<(),String>{Err("Native extensions are Windows-only".into())}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn extension_icons_are_small_local_png_only(){
        let root=std::env::temp_dir().join(format!("velocity-icon-{}",uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        image::RgbaImage::new(48,48).save(root.join("icon.png")).unwrap();
        std::fs::write(root.join("fake.png"),b"<svg onload='alert(1)'/>").unwrap();
        assert!(icon_data(&root,&serde_json::json!({"icons":{"48":"icon.png"}})).unwrap().starts_with("data:image/png;base64,"));
        for path in ["../icon.png","https://example.com/icon.png","fake.png","missing.png"]{
            assert!(icon_data(&root,&serde_json::json!({"icons":{"48":path}})).is_none());
        }
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn declared_pages_only(){
        let root=std::env::temp_dir().join(format!("velocity-extension-{}",uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("ui")).unwrap();
        std::fs::write(root.join("ui/popup.html"),"<p>test</p>").unwrap();
        std::fs::write(root.join("manifest.json"),r#"{"manifest_version":3,"name":"Test","version":"1.0","action":{"default_popup":"ui/popup.html"},"options_page":"../outside.html"}"#).unwrap();
        let m=inspect(&root).unwrap();
        let id="abcdefghijklmnopabcdefghijklmnop";
        let u=page_url(id,&m,false).unwrap();
        assert_eq!(u,format!("chrome-extension://{id}/ui/popup.html"));
        assert_eq!(page_id(&u).as_deref(),Some(id));
        assert!(page_url(id,&m,true).is_none());
        assert!(page_url("bad",&m,false).is_none());
        assert!(page_id("https://abcdefghijklmnopabcdefghijklmnop/").is_none());
        assert!(page_id("chrome-extension://a@abcdefghijklmnopabcdefghijklmnop/").is_none());
        for bad in ["../ui/popup.html","%2e%2e/ui/popup.html","https://example.com/index.html","ui/missing.html","ui/popup.html?x=1"]{
            assert!(html_entry(&root,&serde_json::Value::String(bad.into())).is_none());
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(not(windows))] pub fn popup_events(_: &wry::WebView,_:EventLoopProxy<Event>,_:u64)->Result<(),String>{Err("Native extension popups require Windows".into())}

#[cfg(test)] mod component_tests {
    use super::*;
    #[test] fn hides_engine_components_without_hiding_user_extensions(){
        for name in ["Microsoft Clipboard Extension","Microsoft Edge PDF Viewer"]{
            assert!(engine_component(&Info{id:"internal".into(),name:name.into(),enabled:true}));
        }
        assert!(!engine_component(&Info{id:"other".into(),name:"Shazam".into(),enabled:true}));
    }
}
