//! Local-only, data-only VelMods packs. No scripts, URLs, or arbitrary extraction.
use std::{borrow::Cow,collections::HashSet,fs,io::{Read,Seek,SeekFrom},path::{Path,PathBuf}};
use serde::{Deserialize,Serialize};
use wry::http::{Method,Request,Response};

const MAX_PACK:u64=256*1024*1024;
const MAX_VIDEO:u64=64*1024*1024;
const MAX_POSTER:u64=2*1024*1024;
const MAX_MANIFEST:u64=64*1024;
const MAX_MODS:usize=64;

#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct LocalMod {
    pub id:String,
    pub source_id:String,
    pub name:String,
    pub accent:String,
    pub note:String,
    pub tag:String,
    pub tone:u16,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub remote:Option<crate::public_mods::RemoteMedia>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest{version:u8,packs:Vec<PackSpec>}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PackSpec{id:String,name:String,accent:String,note:String,tag:String,tone:u16}
fn slug(s:&str)->bool {
    !s.is_empty()&&s.len()<=48&&s.as_bytes().iter().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||*b==b'-')
      &&s.as_bytes()[0].is_ascii_alphanumeric()&&s.as_bytes().last().is_some_and(u8::is_ascii_alphanumeric)
}
fn uuid(s:&str)->bool {uuid::Uuid::parse_str(s).is_ok_and(|u|u.to_string()==s)}
fn hex(s:&str)->bool{s.len()==7&&s.starts_with('#')&&s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)}
fn clean(s:&str,max:usize)->bool{!s.trim().is_empty()&&s.chars().count()<=max&&!s.chars().any(char::is_control)}
fn valid_spec(p:&PackSpec)->bool{slug(&p.id)&&clean(&p.name,80)&&clean(&p.note,240)&&clean(&p.tag,40)&&hex(&p.accent)&&(100..=1000).contains(&p.tone)}
pub fn valid_metadata(p:&LocalMod)->bool{
    uuid(&p.id)&&slug(&p.source_id)&&clean(&p.name,80)&&clean(&p.note,240)&&clean(&p.tag,40)&&hex(&p.accent)&&(100..=1000).contains(&p.tone)
}
fn mod_dir(dir:&Path,id:&str)->Option<PathBuf>{uuid(id).then(||dir.join("velmods").join(id))}
fn file_path(dir:&Path,id:&str,name:&str)->Option<PathBuf>{
    if !matches!(name,"video.mp4"|"poster.webp"){return None;}
    Some(mod_dir(dir,id)?.join(name))
}
fn regular_len(path:&Path,max:u64)->Option<u64>{
    let m=fs::symlink_metadata(path).ok()?;
    (m.file_type().is_file()&&m.len()>=12&&m.len()<=max).then_some(m.len())
}
pub(crate) fn mp4(path:&Path)->bool{
    let mut head=[0u8;12];regular_len(path,MAX_VIDEO).is_some()&&fs::File::open(path).and_then(|mut f|f.read_exact(&mut head)).is_ok()&&&head[4..8]==b"ftyp"
}
pub(crate) fn poster(path:&Path)->bool{
    let mut head=[0u8;12];regular_len(path,MAX_POSTER).is_some()&&fs::File::open(path).and_then(|mut f|f.read_exact(&mut head)).is_ok()&&&head[..4]==b"RIFF"&&&head[8..12]==b"WEBP"
}
pub fn available(dir:&Path,id:&str)->bool{
    match (file_path(dir,id,"video.mp4"),file_path(dir,id,"poster.webp")){(Some(v),Some(p))=>mp4(&v)&&poster(&p),_=>false}
}
pub fn remove(dir:&Path,id:&str)->Result<(),String>{
    let p=mod_dir(dir,id).ok_or("Invalid local mod ID.")?;
    if p.exists(){fs::remove_dir_all(p).map_err(|e|e.to_string())?;}Ok(())
}
fn read_entry<R:Read+Seek>(archive:&mut zip::ZipArchive<R>,name:&str,limit:u64)->Result<Vec<u8>,String>{
    let mut z=archive.by_name(name).map_err(|_|format!("Missing pack file: {name}"))?;
    if z.is_dir()||z.size()>limit{return Err(format!("Pack file exceeds its size limit: {name}"));}
    let mut bytes=Vec::new();(&mut z).take(limit+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    if bytes.len() as u64>limit{return Err("Pack file exceeds its size limit.".into());}
    Ok(bytes)
}
fn write_entry<R:Read+Seek>(archive:&mut zip::ZipArchive<R>,name:&str,target:&Path,limit:u64)->Result<u64,String>{
    let mut z=archive.by_name(name).map_err(|_|format!("Missing pack file: {name}"))?;
    if z.is_dir()||z.size()>limit{return Err(format!("Pack file exceeds its size limit: {name}"));}
    let mut out=fs::File::create(target).map_err(|e|e.to_string())?;
    let count=std::io::copy(&mut (&mut z).take(limit+1),&mut out).map_err(|e|e.to_string())?;
    if count>limit{return Err("Pack file exceeds its size limit.".into());}Ok(count)
}
pub fn import(dir:&Path,file:&Path,existing_ids:&[String],room:usize)->Result<Vec<LocalMod>,String>{
    let input=fs::File::open(file).map_err(|e|e.to_string())?;
    if input.metadata().map_err(|e|e.to_string())?.len()>MAX_PACK{return Err("VelMods pack must be smaller than 256 MB.".into());}
    let mut archive=zip::ZipArchive::new(input).map_err(|e|format!("Invalid VelMods pack: {e}"))?;
    let manifest:Manifest=serde_json::from_slice(&read_entry(&mut archive,"manifest.json",MAX_MANIFEST)?).map_err(|e|format!("Invalid manifest: {e}"))?;
    if manifest.version!=1||manifest.packs.is_empty()||manifest.packs.len()>MAX_MODS||archive.len()!=1+manifest.packs.len()*2{return Err("Invalid VelMods v1 pack layout.".into());}
    let mut seen=HashSet::new();
    if manifest.packs.iter().any(|p|!valid_spec(p)||!seen.insert(p.id.clone())){return Err("Invalid or duplicate mod information.".into());}
    let needed=manifest.packs.iter().filter(|p|!existing_ids.contains(&p.id)).count();
    if needed==0{return Ok(vec![]);}
    if needed>room{return Err("Local library is full (64 mods). Remove some mods first.".into());}
    let root=dir.join("velmods");fs::create_dir_all(&root).map_err(|e|e.to_string())?;
    let stage=root.join(format!(".import-{}",uuid::Uuid::new_v4()));
    fs::create_dir(&stage).map_err(|e|e.to_string())?;
    let mut moved=Vec::new();
    let result=(||{
        let mut total=0u64;let mut entries=Vec::new();
        for spec in manifest.packs {
            if existing_ids.contains(&spec.id){continue;}
            let id=uuid::Uuid::new_v4().to_string();let target=stage.join(&id);
            fs::create_dir(&target).map_err(|e|e.to_string())?;
            let video=target.join("video.mp4");let image=target.join("poster.webp");
            total+=write_entry(&mut archive,&format!("{}.mp4",spec.id),&video,MAX_VIDEO)?;
            total+=write_entry(&mut archive,&format!("{}.webp",spec.id),&image,MAX_POSTER)?;
            if total>MAX_PACK||!mp4(&video)||!poster(&image){return Err("Pack contains invalid or oversized media.".into());}
            let reader=image::ImageReader::open(&image).map_err(|e|e.to_string())?.with_guessed_format().map_err(|e|e.to_string())?;
            let (w,h)=reader.into_dimensions().map_err(|e|e.to_string())?;
            if w==0||h==0||w>1920||h>1920{return Err("Wallpaper cover dimensions are invalid.".into());}
            entries.push(LocalMod{id,source_id:spec.id,name:spec.name,accent:spec.accent.to_ascii_lowercase(),note:spec.note,tag:spec.tag,tone:spec.tone,remote:None});
        }
        for p in &entries {
            let target=root.join(&p.id);
            fs::rename(stage.join(&p.id),&target).map_err(|e|e.to_string())?;
            moved.push(target);
        }
        Ok(entries)
    })();
    let _=fs::remove_dir_all(stage);
    if result.is_err(){for target in moved{let _=fs::remove_dir_all(target);}}
    result
}
#[cfg(any(windows,target_os="linux"))]
pub fn choose(dir:&Path,existing_ids:&[String],room:usize)->Result<Option<Vec<LocalMod>>,String>{
    let Some(file)=rfd::FileDialog::new().set_title("Import a local VelMods pack").add_filter("VelMods pack",&["velmods"]).pick_file() else{return Ok(None)};
    import(dir,&file,existing_ids,room).map(Some)
}
#[cfg(not(any(windows,target_os="linux")))]
pub fn choose(_: &Path,_:&[String],_:usize)->Result<Option<Vec<LocalMod>>,String>{Err("Local pack selection requires Windows.".into())}
fn media_path(dir:&Path,uri:&str)->Option<(PathBuf,bool)>{
    let (id,name)=uri.strip_prefix("/mods-media/")?.split_once('/')?;
    let video=name=="video.mp4";
    Some((file_path(dir,id,name)?,video))
}
fn range(raw:&str,len:u64)->Option<(u64,u64)>{
    if len==0{return None;}
    let (a,b)=raw.strip_prefix("bytes=")?.split_once('-')?;
    if b.contains(','){return None;}
    if a.is_empty(){let n=b.parse::<u64>().ok()?;if n==0{return None;}return Some((len.saturating_sub(n),len-1));}
    let start=a.parse::<u64>().ok()?;if start>=len{return None;}
    let end=if b.is_empty(){len-1}else{b.parse::<u64>().ok()?.min(len-1)};
    (start<=end).then_some((start,end))
}
pub fn response<T>(dir:&Path,request:&Request<T>)->Response<Cow<'static,[u8]>>{
    let empty=|status:u16|Response::builder().status(status).header("Cache-Control","no-store").body(Cow::Borrowed(&b""[..])).expect("local media response");
    if request.method()!=Method::GET&&request.method()!=Method::HEAD{return empty(405);}
    let Some((path,video))=media_path(dir,request.uri().path())else{return empty(404)};
    if (video&&!mp4(&path))||(!video&&!poster(&path)){return empty(404);}
    let Some(len)=regular_len(&path,if video{MAX_VIDEO}else{MAX_POSTER})else{return empty(404)};
    let raw=request.headers().get("Range");
    let (start,end)=match raw{
        None=>(0,len-1),
        Some(v)=>match v.to_str().ok().and_then(|s|range(s,len)){Some(r)=>r,None=>return Response::builder().status(416).header("Content-Range",format!("bytes */{len}")).header("Cache-Control","no-store").body(Cow::Borrowed(&b""[..])).expect("range response")}
    };
    // Chromium requests open-ended ranges when starting an MP4. Return a bounded
    // initial slice, so WebView2 can decode without copying the complete video
    // through the native custom-protocol bridge. Explicit/suffix ranges stay exact.
    let end=if video&&raw.and_then(|v|v.to_str().ok()).is_some_and(|s|s.ends_with('-')){
        end.min(start.saturating_add(2*1024*1024-1))
    }else{end};
    let size=end-start+1;
    let body=if request.method()==Method::HEAD{Cow::Borrowed(&b""[..])}else{
        let Ok(mut file)=fs::File::open(path)else{return empty(404)};
        if file.seek(SeekFrom::Start(start)).is_err(){return empty(500);}
        let mut bytes=Vec::with_capacity(size as usize);
        if file.take(size).read_to_end(&mut bytes).is_err()||bytes.len() as u64!=size{return empty(500);}
        Cow::Owned(bytes)
    };
    let mut out=Response::builder().status(if raw.is_some(){206}else{200}).header("Content-Type",if video{"video/mp4"}else{"image/webp"}).header("Content-Length",size.to_string()).header("Accept-Ranges","bytes").header("Cache-Control","private, max-age=3600").header("X-Content-Type-Options","nosniff");
    if raw.is_some(){out=out.header("Content-Range",format!("bytes {start}-{end}/{len}"));}
    out.body(body).expect("local media response")
}

#[cfg(test)]mod tests{
    use super::*;
    #[test]fn allowlisted_media_and_ranges(){
        let dir=std::env::temp_dir().join(format!("velocity-mod-test-{}",uuid::Uuid::new_v4()));
        let id=uuid::Uuid::new_v4().to_string();let p=mod_dir(&dir,&id).unwrap();fs::create_dir_all(&p).unwrap();
        fs::write(p.join("video.mp4"),b"\0\0\0\x10ftypisomdata").unwrap();
        let req=Request::builder().uri(format!("/mods-media/{id}/video.mp4")).header("Range","bytes=4-7").body(()).unwrap();
        let out=response(&dir,&req);assert_eq!(out.status(),206);assert_eq!(out.body().as_ref(),b"ftyp");
        assert_eq!(out.headers()["Content-Type"],"video/mp4");
        let req=Request::builder().uri(format!("/mods-media/{id}/video.mp4")).method("HEAD").body(()).unwrap();assert!(response(&dir,&req).body().is_empty());
        assert!(media_path(&dir,"/mods-media/../state.json").is_none());assert!(media_path(&dir,&format!("/mods-media/{id}/../../state.json")).is_none());
        assert_eq!(range("bytes=-4",16),Some((12,15)));assert_eq!(range("bytes=3-999",16),Some((3,15)));assert!(range("bytes=1-2,3-4",16).is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]fn pack_import_and_duplicate_detection(){
        use std::io::{Cursor,Write};
        let dir=std::env::temp_dir().join(format!("velocity-pack-test-{}",uuid::Uuid::new_v4()));fs::create_dir_all(&dir).unwrap();
        let pack=dir.join("test.velmods");let mut zip=zip::ZipWriter::new(fs::File::create(&pack).unwrap());
        let options=zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file("manifest.json",options).unwrap();zip.write_all(br##"{"version":1,"packs":[{"id":"test","name":"Local test","accent":"#abcdef","note":"Test media","tag":"Nature","tone":330}]}"##).unwrap();
        zip.start_file("test.mp4",options).unwrap();zip.write_all(b"\0\0\0\x10ftypisomdata").unwrap();
        let mut poster=Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(2,2).write_to(&mut poster,image::ImageFormat::WebP).unwrap();
        zip.start_file("test.webp",options).unwrap();zip.write_all(&poster.into_inner()).unwrap();zip.finish().unwrap();
        let mods=import(&dir,&pack,&[],64).unwrap();assert_eq!(mods.len(),1);assert!(valid_metadata(&mods[0]));assert!(available(&dir,&mods[0].id));
        assert!(import(&dir,&pack,&["test".into()],63).unwrap().is_empty());assert!(import(&dir,&pack,&[],0).is_err());
        remove(&dir,&mods[0].id).unwrap();assert!(!available(&dir,&mods[0].id));fs::remove_dir_all(dir).unwrap();
    }
    #[test]fn open_video_range_is_bounded_but_explicit_range_is_exact(){
        let dir=std::env::temp_dir().join(format!("velocity-range-test-{}",uuid::Uuid::new_v4()));
        let id=uuid::Uuid::new_v4().to_string();let p=mod_dir(&dir,&id).unwrap();fs::create_dir_all(&p).unwrap();
        let mut bytes=vec![0u8;5*1024*1024];bytes[4..8].copy_from_slice(b"ftyp");fs::write(p.join("video.mp4"),&bytes).unwrap();
        let uri=format!("/mods-media/{id}/video.mp4");
        let req=Request::builder().uri(uri.as_str()).header("Range","bytes=0-").body(()).unwrap();
        let out=response(&dir,&req);assert_eq!(out.status(),206);assert_eq!(out.body().len(),2*1024*1024);assert_eq!(out.headers()["Content-Range"],"bytes 0-2097151/5242880");
        let req=Request::builder().uri(uri.as_str()).header("Range","bytes=2097152-").body(()).unwrap();let out=response(&dir,&req);assert_eq!(out.body().len(),2*1024*1024);
        let req=Request::builder().uri(uri.as_str()).header("Range","bytes=1-4194303").body(()).unwrap();assert_eq!(response(&dir,&req).body().len(),4194303);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]fn strict_manifest_ids(){assert!(!slug("../escape"));assert!(!slug("mod.png"));assert!(slug("local-wallpaper"));assert!(!slug(""));assert!(!hex("url(...)"));}
}
