//! Native WebView2 extensions in the website profile only. No page IPC or shell access.
use serde::{Deserialize,Serialize};
use std::path::{Path,PathBuf};
use winit::event_loop::EventLoopProxy;
use crate::Event;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Info {pub id:String,pub name:String,pub enabled:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Manifest {pub name:String,pub version:String,pub permissions:Vec<String>,pub path:PathBuf}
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
    Ok(Manifest{name,version,permissions,path})
}
#[derive(Clone,Debug)]pub enum Operation {List,Install(Manifest),Enable(String,bool),Remove(String)}
#[cfg(windows)] pub fn choose()->Option<PathBuf>{rfd::FileDialog::new().set_title("Select unpacked Chrome extension folder").pick_folder()}
#[cfg(not(windows))] pub fn choose()->Option<PathBuf>{None}
#[cfg(windows)] mod native {
    use super::*;
    use wry::{WebView,WebViewExtWindows};
    use windows::core::{Interface,PWSTR,HSTRING};
    use webview2_com::{Microsoft::Web::WebView2::Win32::*,ProfileGetBrowserExtensionsCompletedHandler,ProfileAddBrowserExtensionCompletedHandler,BrowserExtensionEnableCompletedHandler,BrowserExtensionRemoveCompletedHandler,take_pwstr};
    unsafe fn info(e:&ICoreWebView2BrowserExtension)->windows::core::Result<Info>{let mut raw=PWSTR::null();e.Id(&mut raw)?;let id=take_pwstr(raw);let mut raw=PWSTR::null();e.Name(&mut raw)?;let name=take_pwstr(raw);let mut enabled=Default::default();e.IsEnabled(&mut enabled)?;Ok(Info{id,name,enabled:enabled.as_bool()})}
    fn done(p:&EventLoopProxy<Event>, result:Result<(String,Option<(String,Manifest)>),String>){let _=p.send_event(Event::ExtensionDone(result));}
    pub fn run(view:&WebView,op:Operation,p:EventLoopProxy<Event>)->Result<(),String>{unsafe{
        let profile=view.webview().cast::<ICoreWebView2_13>().and_then(|w|w.Profile()).and_then(|x|x.cast::<ICoreWebView2Profile7>()).map_err(|e|format!("Extensions require an updated WebView2 Runtime: {e}"))?;
        if let Operation::Install(m)=op{
            let path=HSTRING::from(m.path.as_os_str());
            let handler=ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |status,ext|{
                let r=(||{status.map_err(|e|e.to_string())?;let e=ext.ok_or("No extension returned")?;let i=info(&e).map_err(|e|e.to_string())?;Ok((format!("Installed {}",i.name),Some((i.id,m))))})();done(&p,r);Ok(())
            }));return profile.AddBrowserExtension(&path,&handler).map_err(|e|e.to_string());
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
#[cfg(windows)]pub use native::run;
#[cfg(not(windows))]pub fn run(_: &wry::WebView,_:Operation,_:EventLoopProxy<Event>)->Result<(),String>{Err("Native extensions are Windows-only".into())}
