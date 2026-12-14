//! Profile-local BeanCat media. Only the fixed clip path is served to the browser shell.
use std::{borrow::Cow,fs,io::{Read,Seek,SeekFrom},path::Path};
use wry::http::{Request,Response,Method};
const LIMIT:u64=64*1024*1024;
fn clip(dir:&Path)->std::path::PathBuf{dir.join("beancat.mp4")}
pub fn available(dir:&Path)->bool{fs::metadata(clip(dir)).is_ok_and(|m|m.is_file()&&m.len()>12&&m.len()<=LIMIT)}
#[cfg(windows)]
pub fn choose(dir:&Path)->Result<bool,String>{
    let Some(src)=rfd::FileDialog::new().set_title("Choose the BeanCat MP4 video").add_filter("MP4 video",&["mp4"]).pick_file() else{return Ok(false)};
    let input=fs::File::open(src).map_err(|_|"Cannot open the selected video.".to_string())?;
    let mut bytes=Vec::new();
    input.take(LIMIT+1).read_to_end(&mut bytes).map_err(|_|"Cannot read the selected video.".to_string())?;
    if bytes.len() as u64>LIMIT||bytes.len()<12||&bytes[4..8]!=b"ftyp"{return Err("Choose a valid MP4 video smaller than 64 MB.".into());}
    let temp=dir.join(format!("beancat-{}.tmp",uuid::Uuid::new_v4()));
    let result=(||{fs::write(&temp,bytes).map_err(|_|"Could not save the clip.".to_string())?;fs::rename(&temp,clip(dir)).map_err(|_|"Could not replace the clip. Close the player and try again.".to_string())?;Ok(true)})();
    if result.is_err(){let _=fs::remove_file(temp);}
    result
}
#[cfg(not(windows))]
pub fn choose(_: &Path)->Result<bool,String>{Err("Video import requires Windows.".into())}
fn range(raw:&str,len:u64)->Option<(u64,u64)>{
    if len==0{return None;}
    let s=raw.strip_prefix("bytes=")?;
    if s.contains(','){return None;}
    let (left,right)=s.split_once('-')?;
    if left.is_empty(){
        let count=right.parse::<u64>().ok()?;
        if count==0{return None;}
        return Some((len.saturating_sub(count),len-1));
    }
    let start=left.parse::<u64>().ok()?;
    if start>=len{return None;}
    let end=if right.is_empty(){len-1}else{right.parse::<u64>().ok()?.min(len-1)};
    (start<=end).then_some((start,end))
}
pub fn response<T>(dir:&Path,request:&Request<T>)->Response<Cow<'static,[u8]>>{
    let empty=|status:u16|Response::builder().status(status).header("Cache-Control","no-store").body(Cow::Borrowed(&b""[..])).expect("static media response");
    if request.method()!=Method::GET&&request.method()!=Method::HEAD{return empty(405);}
    let Ok(mut file)=fs::File::open(clip(dir)) else{return empty(404);};
    let Ok(meta)=file.metadata() else{return empty(404);};
    let len=meta.len();
    if !meta.is_file()||len<12||len>LIMIT{return empty(404);}
    let range_header=request.headers().get("Range");
    let (start,end)=match range_header{
        None=>(0,len-1),
        Some(value)=>match value.to_str().ok().and_then(|s|range(s,len)){
            Some(r)=>r,None=>return Response::builder().status(416).header("Content-Range",format!("bytes */{len}")).header("Cache-Control","no-store").body(Cow::Borrowed(&b""[..])).expect("range response")
        }
    };
    let size=end-start+1;
    let mut body=Vec::new();
    if request.method()!=Method::HEAD{
        if file.seek(SeekFrom::Start(start)).is_err()||file.take(size).read_to_end(&mut body).is_err()||body.len() as u64!=size{return empty(500);}
    }
    let mut out=Response::builder().status(if range_header.is_some(){206}else{200}).header("Content-Type","video/mp4").header("Content-Length",size.to_string()).header("Accept-Ranges","bytes").header("Cache-Control","no-store").header("X-Content-Type-Options","nosniff");
    if range_header.is_some(){out=out.header("Content-Range",format!("bytes {start}-{end}/{len}"));}
    out.body(Cow::Owned(body)).expect("media response")
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn ranges(){assert_eq!(range("bytes=0-9",100),Some((0,9)));assert_eq!(range("bytes=90-",100),Some((90,99)));assert_eq!(range("bytes=-10",100),Some((90,99)));assert_eq!(range("bytes=90-999",100),Some((90,99)));assert_eq!(range("bytes=100-",100),None);assert_eq!(range("bytes=9-2",100),None);assert_eq!(range("bytes=0-1,4-5",100),None);}
}
