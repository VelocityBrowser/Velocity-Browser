//! First-party, compile-time bundled Web Themes extension. Install through the
//! same WebView2 profile extension API used for reviewed unpacked extensions.
use std::{fs::{self, OpenOptions},io::Write,path::{Path,PathBuf}};
use crate::extensions::{self,Manifest};

const FILES:&[(&str,&[u8])]=&[
    ("manifest.json",include_bytes!("../bundled/velocity-web-themes/manifest.json")),
    ("settings.js",include_bytes!("../bundled/velocity-web-themes/settings.js")),
    ("theme.js",include_bytes!("../bundled/velocity-web-themes/theme.js")),
    ("theme.css",include_bytes!("../bundled/velocity-web-themes/theme.css")),
    ("popup.js",include_bytes!("../bundled/velocity-web-themes/popup.js")),
    ("popup.html",include_bytes!("../bundled/velocity-web-themes/popup.html")),
    ("popup.css",include_bytes!("../bundled/velocity-web-themes/popup.css")),
    ("icons/16.png",include_bytes!("../bundled/velocity-web-themes/icons/16.png")),
    ("icons/32.png",include_bytes!("../bundled/velocity-web-themes/icons/32.png")),
    ("icons/48.png",include_bytes!("../bundled/velocity-web-themes/icons/48.png")),
    ("icons/128.png",include_bytes!("../bundled/velocity-web-themes/icons/128.png")),
];
fn path(dir:&Path)->PathBuf{dir.join("builtin-extensions").join("velocity-web-themes-1-0-1")}
fn plain(meta:&fs::Metadata)->bool{
    if meta.file_type().is_symlink(){return false;}
    #[cfg(windows)] {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes()&0x400!=0{return false;}
    }
    true
}
fn directory(p:&Path)->Result<(),String>{
    match fs::create_dir(p){Ok(())=>{},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{},Err(e)=>return Err(e.to_string())}
    let m=fs::symlink_metadata(p).map_err(|e|e.to_string())?;
    if !plain(&m)||!m.is_dir(){return Err("Invalid bundled extension directory".into());}
    Ok(())
}
fn verified(dir:&Path)->Result<(),String>{
    for p in [dir.join("builtin-extensions"),path(dir),path(dir).join("icons")]{
        let m=fs::symlink_metadata(p).map_err(|e|e.to_string())?;
        if !plain(&m)||!m.is_dir(){return Err("Invalid bundled extension directory".into());}
    }
    let root=path(dir);
    for (name,bytes) in FILES{
        let file=root.join(name);
        let m=fs::symlink_metadata(&file).map_err(|e|e.to_string())?;
        if !plain(&m)||!m.is_file()||m.len()!=bytes.len() as u64||fs::read(&file).map_err(|e|e.to_string())?.as_slice()!=*bytes{
            return Err("Bundled Web Themes files have changed; reinstall Velocity to restore them.".into());
        }
    }
    for relative in ["","icons"]{
        for entry in fs::read_dir(root.join(relative)).map_err(|e|e.to_string())?{
            let e=entry.map_err(|e|e.to_string())?;
            let name=e.file_name();let name=name.to_str().ok_or("Unknown bundled extension file")?;
            let rel=if relative.is_empty(){name.to_owned()}else{format!("{relative}/{name}")};
            if rel!="icons"&&!FILES.iter().any(|(n,_)|*n==rel){return Err("Unexpected bundled extension file".into());}
        }
    }
    Ok(())
}
pub fn prepare(dir:&Path)->Result<Manifest,String>{
    let root=path(dir);
    directory(&dir.join("builtin-extensions"))?;
    directory(&root)?;
    directory(&root.join("icons"))?;
    for (name,bytes) in FILES{
        let file=root.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&file){
            Ok(mut out)=>out.write_all(bytes).map_err(|e|e.to_string())?,
            Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{},
            Err(e)=>return Err(e.to_string()),
        }
    }
    verified(dir)?;
    extensions::inspect(&root)
}
pub fn is_bundled(dir:&Path,m:&Manifest)->bool{
    m.path==path(dir)&&verified(dir).is_ok()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundle_is_exact_and_does_not_overwrite_changes(){
        let dir=std::env::temp_dir().join(format!("velocity-web-themes-{}",uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let m=prepare(&dir).unwrap();
        assert_eq!(m.name,"Velocity – Web Themes");
        assert_eq!(m.popup.as_deref(),Some("popup.html"));
        assert!(is_bundled(&dir,&m));
        assert_eq!(prepare(&dir).unwrap(),m);
        let file=m.path.join("theme.js");fs::write(&file,b"changed").unwrap();
        assert!(prepare(&dir).is_err());assert_eq!(fs::read(file).unwrap(),b"changed");
        fs::remove_dir_all(dir).unwrap();
    }
}
