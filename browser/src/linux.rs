//! Linux desktop backend. Wry's winit child windows require X11; XWayland works
//! on modern Wayland desktops without changing the session's settings.
use std::{cell::{Cell,RefCell}, collections::HashMap, fs::{DirBuilder,File,OpenOptions}, os::unix::fs::{DirBuilderExt,OpenOptionsExt}, path::{Path,PathBuf}, rc::Rc};
use winit::event_loop::EventLoopProxy;
use crate::Event;

fn absolute_var(name:&str)->Option<PathBuf>{
    std::env::var_os(name).map(PathBuf::from).filter(|p|p.is_absolute())
}
pub fn data_dir()->Result<PathBuf,String>{
    absolute_var("XDG_DATA_HOME").or_else(||absolute_var("HOME").map(|p|p.join(".local/share")))
        .map(|p|p.join("velocity-browser")).ok_or_else(||"Set HOME or XDG_DATA_HOME to an absolute directory.".into())
}
pub fn prepare_profile()->Result<File,String>{
    let dir=data_dir()?;
    DirBuilder::new().recursive(true).mode(0o700).create(&dir).map_err(|e|format!("Could not create profile: {e}"))?;
    let lock=OpenOptions::new().read(true).write(true).create(true).mode(0o600).open(dir.join("instance.lock")).map_err(|e|e.to_string())?;
    fs2::FileExt::try_lock_exclusive(&lock).map_err(|e|format!("Velocity is already running, or its profile could not be locked: {e}"))?;
    Ok(lock)
}
pub fn init()->Result<(),String>{
    if std::env::var_os("DISPLAY").is_none(){return Err("This Linux preview requires an X11 or XWayland display.".into());}
    // Set only this process's backend, before GTK or winit opens a display.
    std::env::set_var("GDK_BACKEND","x11");
    gtk::init().map_err(|e|format!("Could not initialise GTK: {e}"))?;
    // Wry's winit integration documents an asynchronous GLXBadWindow
    // (170) from GTK's embedded X11 child renderer. Winit otherwise
    // attributes it to the next unrelated window request and panics.
    // Match only the observed GLX error, not ordinary X11 errors.
    winit::platform::x11::register_xlib_error_hook(Box::new(|_display,error|{
        let error=error as *const x11_dl::xlib::XErrorEvent;
        !error.is_null() && unsafe{(*error).error_code==170}
    }));
    Ok(())
}
pub fn downloads_folder()->Option<PathBuf>{
    // xdg-user-dir respects a user's configured (including translated) Downloads folder.
    std::process::Command::new("xdg-user-dir").arg("DOWNLOAD").output().ok()
        .filter(|o|o.status.success()).and_then(|o|String::from_utf8(o.stdout).ok())
        .map(|s|PathBuf::from(s.trim())).filter(|p|p.is_absolute()&&p.is_dir())
        .or_else(||absolute_var("HOME").map(|p|p.join("Downloads")).filter(|p|p.is_dir()))
}
fn safe_name(path:&Path)->String{
    path.file_name().and_then(|s|s.to_str()).filter(|s|!s.is_empty()&&*s!="."&&*s!=".."&&!s.chars().any(char::is_control)).unwrap_or("download").chars().take(180).collect()
}
// Downloads are explicitly user-selected, never silently executed, and never
// deliberately replace an existing destination. Linux preview records start/end;
// WebView2's native progress and pause controls are not emulated.
pub fn downloads<'a>(builder:wry::WebViewBuilder<'a>,proxy:EventLoopProxy<Event>,active:Rc<Cell<usize>>)->wry::WebViewBuilder<'a>{
    let pending=Rc::new(RefCell::new(HashMap::<PathBuf,(String,String)>::new()));
    let started=pending.clone();let p=proxy.clone();let count=active.clone();
    builder.with_download_started_handler(move |url,path|{
        let mut dialog=rfd::FileDialog::new().set_title("Save download").set_file_name(safe_name(path));
        if let Some(dir)=downloads_folder(){dialog=dialog.set_directory(dir);}
        let Some(dest)=dialog.save_file() else{return false};
        if !dest.is_absolute()||dest.exists(){return false;}
        let id=uuid::Uuid::new_v4().to_string();
        if started.borrow().contains_key(&dest){return false;}
        started.borrow_mut().insert(dest.clone(),(id.clone(),url.clone()));
        count.set(count.get().saturating_add(1));*path=dest;
        let _=p.send_event(Event::DownloadStart(id,url,path.to_string_lossy().into_owned()));true
    }).with_download_completed_handler(move |url,path,success|{
        let key=path.as_ref().filter(|path|pending.borrow().contains_key(*path)).cloned()
            .or_else(||{let map=pending.borrow();let mut matches=map.iter().filter(|(_,(_,u))|u==&url);let first=matches.next().map(|(p,_)|p.clone());if matches.next().is_none(){first}else{None}});
        if let Some(key)=key{if let Some((id,_))=pending.borrow_mut().remove(&key){
            active.set(active.get().saturating_sub(1));
            let size=if success{std::fs::metadata(&key).ok().map(|m|m.len().min(i64::MAX as u64) as i64).unwrap_or(0)}else{0};
            let _=proxy.send_event(Event::DownloadUpdate(id,size,size,if success{"Completed"}else{"Failed"},Some(key)));
        }}
    })
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn download_names_are_local(){assert_eq!(safe_name(Path::new("../../a.zip")),"a.zip");assert_eq!(safe_name(Path::new("/")),"download");}
}
