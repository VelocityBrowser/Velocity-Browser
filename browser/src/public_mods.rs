//! Read-only, data-only public catalogue. Media always comes from a fixed GitHub branch.
use std::{collections::HashSet,fs,io::{Read,Write},path::Path,time::Duration};
use serde::{Deserialize,Serialize};
use sha2::{Digest,Sha256};
use crate::local_mods::{self,LocalMod};

const BASE:&str="https://raw.githubusercontent.com/VelocityBrowser/Velocity-Browser/velmods-catalogue";
pub const LIMIT:usize=128;
const MAX_VIDEO:u64=64*1024*1024;
const MAX_COVER:u64=2*1024*1024;

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteMedia {
    pub video_sha256:String,pub poster_sha256:String,pub video_bytes:u64,pub poster_bytes:u64,
    #[serde(default,skip_serializing_if="Vec::is_empty")] pub video_parts:Vec<u64>,
}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
impl RemoteMedia {
    pub fn valid(&self)->bool{
        hash_ok(&self.video_sha256)&&hash_ok(&self.poster_sha256)&&(12..=MAX_VIDEO).contains(&self.video_bytes)&&(12..=MAX_COVER).contains(&self.poster_bytes)&&
        (self.video_parts.is_empty()||(self.video_parts.len()<=16&&self.video_parts.iter().all(|n|(1..=10_000_000).contains(n))&&self.video_parts.iter().sum::<u64>()==self.video_bytes))
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalogue{version:u8,packs:Vec<LocalMod>}
fn agent()->ureq::Agent{
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(90))).max_redirects(0).build().into()
}
fn parse(bytes:&[u8])->Result<Vec<LocalMod>,String>{
    let c:Catalogue=serde_json::from_slice(bytes).map_err(|e|format!("Invalid public catalogue: {e}"))?;
    if c.version!=1||c.packs.len()>LIMIT{return Err("Unsupported or oversized catalogue.".into());}
    let mut ids=HashSet::new();
    if c.packs.iter().any(|m|!local_mods::valid_metadata(m)||m.remote.as_ref().is_none_or(|r|!r.valid())||!ids.insert(m.id.clone())){
        return Err("Invalid or duplicate public mod metadata.".into());
    }
    Ok(c.packs)
}
fn matches(path:&Path,n:u64,hash:&str)->bool{
    let Ok(meta)=fs::symlink_metadata(path)else{return false;};
    if !meta.file_type().is_file()||meta.len()!=n{return false;}
    let Ok(mut f)=fs::File::open(path)else{return false;};
    let mut sha=Sha256::new();let mut buf=[0u8;65536];let mut total=0u64;
    loop{let Ok(k)=f.read(&mut buf)else{return false;};if k==0{break;}total+=k as u64;if total>n{return false;}sha.update(&buf[..k]);}
    total==n&&format!("{:x}",sha.finalize())==hash
}
fn fetch_file(a:&ureq::Agent,dir:&Path,m:&LocalMod,video:bool)->Result<(),String>{
    let remote=m.remote.as_ref().filter(|r|r.valid()).ok_or("Invalid public mod.")?;
    if !local_mods::valid_metadata(m){return Err("Invalid public mod ID.".into());}
    let (name,n,sha)=if video{("video.mp4",remote.video_bytes,&remote.video_sha256)}else{("poster.webp",remote.poster_bytes,&remote.poster_sha256)};
    let folder=dir.join("velmods").join(&m.id);fs::create_dir_all(&folder).map_err(|e|e.to_string())?;
    let path=folder.join(name);
    if matches(&path,n,sha){return Ok(());}
    let url=format!("{BASE}/media/{}/{name}",m.id);
    let stage=folder.join(format!(".download-{}",uuid::Uuid::new_v4()));
    let result=(||->Result<(),String>{
        let mut file=fs::OpenOptions::new().write(true).create_new(true).open(&stage).map_err(|e|e.to_string())?;
        let parts=if video&&!remote.video_parts.is_empty(){remote.video_parts.iter().enumerate().map(|(i,n)|(format!("{BASE}/media/{}/video.{i:03}",m.id),*n)).collect::<Vec<_>>()}else{vec![(url,n)]};
        let mut size=0u64;
        for (url,expected) in parts{
            let mut response=a.get(&url).header("User-Agent","Velocity-VelMods").call().map_err(|e|format!("Download failed: {e}"))?;
            let bytes=response.body_mut().with_config().limit(expected+1).read_to_vec().map_err(|e|e.to_string())?;
            if bytes.len() as u64!=expected{return Err("Unexpected download size.".into());}
            file.write_all(&bytes).map_err(|e|e.to_string())?;size+=expected;
        }
        file.flush().map_err(|e|e.to_string())?;drop(file);
        if size!=n||!matches(&stage,n,sha){return Err("Download checksum mismatch.".into());}
        // The catalogue is data only; don't decode unbounded cover images.
        if video{
            if !local_mods::mp4(&stage){return Err("Invalid video.".into());}
        }else{
            if !local_mods::poster(&stage){return Err("Invalid cover.".into());}
            let (w,h)=image::ImageReader::open(&stage).map_err(|e|e.to_string())?.with_guessed_format().map_err(|e|e.to_string())?.into_dimensions().map_err(|e|e.to_string())?;
            if w==0||h==0||w>1920||h>1920{return Err("Invalid cover dimensions.".into());}
        }
        fs::rename(&stage,&path).map_err(|e|e.to_string())?;
        Ok(())
    })();
    if result.is_err(){let _=fs::remove_file(&stage);}result
}
pub fn refresh(dir:&Path)->Result<Vec<LocalMod>,String>{
    let a=agent();
    let mut r=a.get(format!("{BASE}/catalogue.json")).header("User-Agent","Velocity-VelMods").header("Cache-Control","no-cache").call().map_err(|e|format!("Could not refresh VelMods: {e}"))?;
    let bytes=r.body_mut().with_config().limit(256*1024).read_to_vec().map_err(|e|e.to_string())?;
    let packs=parse(&bytes)?;
    // Only small static covers are fetched for browsing. Videos are opt-in.
    for m in &packs{fetch_file(&a,dir,m,false)?;}
    Ok(packs)
}
pub fn download(dir:&Path,m:&LocalMod)->Result<(),String>{
    let a=agent();fetch_file(&a,dir,m,false)?;fetch_file(&a,dir,m,true)
}
pub fn ready(dir:&Path,m:&LocalMod)->bool{
    // Presence/type/size check for UI. Hashes are checked when fetching the file.
    let Some(r)=&m.remote else{return local_mods::available(dir,&m.id);};
    local_mods::available(dir,&m.id)&&fs::metadata(dir.join("velmods").join(&m.id).join("video.mp4")).is_ok_and(|x|x.len()==r.video_bytes)
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn parse_fixed_origin_catalogue(){
        assert!(parse(br#"{"version":1,"packs":[]}"#).unwrap().is_empty());
        assert!(parse(br#"{"version":2,"packs":[]}"#).is_err());
        assert!(parse(br#"{"version":1,"packs":[{"id":"../../bad","remote":{"url":"https://bad.example"}}]}"#).is_err());
        assert!(!hash_ok("abc"));assert!(hash_ok(&"a".repeat(64)));
        assert!(BASE.ends_with("/velmods-catalogue"));
    }
}
