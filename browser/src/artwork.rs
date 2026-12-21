//! User-selected local artwork. Bound and decode raster files; preserve validated GIF animation for wallpapers.
use std::{fs, io::{Cursor, Read}, path::{Path,PathBuf}};
const MAX_INPUT:u64=20*1024*1024;
const MAX_OUTPUT:u64=12*1024*1024;
pub fn valid_id(id:&str)->bool {
    uuid::Uuid::parse_str(id).is_ok_and(|u|u.to_string()==id)
}
fn path(dir:&Path,id:&str)->Option<PathBuf>{
    valid_id(id).then(||dir.join("artwork").join(format!("{id}.png")))
}
pub(crate) fn raster(bytes:&[u8],size:u32)->Result<Vec<u8>,String>{
    let mut reader=image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|e|e.to_string())?;
    let mut limits=image::Limits::default();
    limits.max_image_width=Some(8192);limits.max_image_height=Some(8192);limits.max_alloc=Some(160*1024*1024);
    reader.limits(limits);
    let image=reader.decode().map_err(|e|format!("Cannot decode image: {e}"))?;
    let scaled=image.thumbnail(size,size);
    let mut out=Cursor::new(Vec::new());
    scaled.write_to(&mut out,image::ImageFormat::Png).map_err(|e|e.to_string())?;
    let bytes=out.into_inner();
    if bytes.len() as u64>MAX_OUTPUT{return Err("Image is too large after conversion.".into());}
    Ok(bytes)
}
fn validate_gif(bytes:&[u8])->Result<(),String>{
    use image::{AnimationDecoder,ImageDecoder};
    if bytes.len() as u64>MAX_INPUT||!(bytes.starts_with(b"GIF87a")||bytes.starts_with(b"GIF89a")){return Err("Invalid GIF or file exceeds 20 MB.".into());}
    let mut decoder=image::codecs::gif::GifDecoder::new(Cursor::new(bytes)).map_err(|e|format!("Cannot decode GIF: {e}"))?;
    let (w,h)=decoder.dimensions();
    if w==0||h==0||w>1920||h>1920{return Err("GIF dimensions must be at most 1920 × 1920.".into());}
    let mut limits=image::Limits::default();limits.max_image_width=Some(1920);limits.max_image_height=Some(1920);limits.max_alloc=Some(64*1024*1024);
    decoder.set_limits(limits).map_err(|e|e.to_string())?;
    let mut count=0u64;
    for frame in decoder.into_frames(){count+=1;if count>600||count*u64::from(w)*u64::from(h)>160_000_000{return Err("GIF is too long or too large to animate efficiently.".into());}frame.map_err(|e|format!("Cannot decode GIF frame: {e}"))?;}
    if count==0{return Err("GIF contains no frames.".into());}Ok(())
}
#[cfg(any(windows,target_os="linux"))]
fn choose_local(dir:&Path,size:u32,allow_gif:bool)->Result<Option<String>,String>{
    let extensions:&[&str]=if allow_gif{&["png","jpg","jpeg","webp","bmp","ico","gif"]}else{&["png","jpg","jpeg","webp","bmp","ico"]};
    let Some(file)=rfd::FileDialog::new().set_title("Choose a local image").add_filter("Images",extensions).pick_file() else{return Ok(None)};
    let f=fs::File::open(file).map_err(|e|e.to_string())?;
    let mut bytes=Vec::new();f.take(MAX_INPUT+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    if bytes.len() as u64>MAX_INPUT{return Err("Choose an image smaller than 20 MB.".into());}
    let gif=allow_gif&&(bytes.starts_with(b"GIF87a")||bytes.starts_with(b"GIF89a"));
    let bytes=if gif{validate_gif(&bytes)?;bytes}else{raster(&bytes,size)?};
    fs::create_dir_all(dir.join("artwork")).map_err(|e|e.to_string())?;
    let id=uuid::Uuid::new_v4().to_string();
    let target=if gif{dir.join("artwork").join(format!("{id}.gif"))}else{path(dir,&id).unwrap()};
    fs::write(target,bytes).map_err(|e|e.to_string())?;
    Ok(Some(if gif{format!("{id}.gif")}else{id}))
}
#[cfg(any(windows,target_os="linux"))]
pub fn choose(dir:&Path,size:u32)->Result<Option<String>,String>{choose_local(dir,size,false)}
#[cfg(any(windows,target_os="linux"))]
pub fn choose_wallpaper(dir:&Path)->Result<Option<String>,String>{choose_local(dir,1920,true)}
#[cfg(not(any(windows,target_os="linux")))]
pub fn choose_wallpaper(_: &Path)->Result<Option<String>,String>{Err("Local wallpaper selection requires Windows.".into())}
#[cfg(not(any(windows,target_os="linux")))]
pub fn choose(_: &Path,_:u32)->Result<Option<String>,String>{Err("Local artwork selection requires Windows.".into())}
pub fn read(dir:&Path,uri_path:&str)->Option<Vec<u8>>{
    let name=uri_path.strip_prefix("/artwork/")?;
    let (id,gif)=if let Some(id)=name.strip_suffix(".gif"){(id,true)}else{(name.strip_suffix(".png")?,false)};
    if !valid_id(id){return None;}
    let file=fs::File::open(if gif{dir.join("artwork").join(format!("{id}.gif"))}else{path(dir,id)?}).ok()?;
    let limit=if gif{MAX_INPUT}else{MAX_OUTPUT};let mut bytes=Vec::new();file.take(limit+1).read_to_end(&mut bytes).ok()?;
    let valid=if gif{bytes.starts_with(b"GIF87a")||bytes.starts_with(b"GIF89a")}else{bytes.starts_with(b"\x89PNG\r\n\x1a\n")};
    (bytes.len() as u64<=limit&&valid).then_some(bytes)
}
pub fn favicon(bytes:&[u8])->Option<String>{
    if bytes.len()>256*1024 || !bytes.starts_with(b"\x89PNG\r\n\x1a\n"){return None;}
    // WebView2 already encodes PNG; use a strict, much smaller raster size for tab chrome.
    let png=raster(bytes,32).ok()?;
    if png.len()>8192{return None;}
    Some(format!("data:image/png;base64,{}",base64::Engine::encode(&base64::engine::general_purpose::STANDARD,png)))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn artwork_path_is_restricted(){
        let root=Path::new("profile");
        assert!(path(root,"../../state.json").is_none());
        assert!(read(root,"/artwork/../state.json").is_none());
        let id=uuid::Uuid::new_v4().to_string();
        assert_eq!(path(root,&id).unwrap(),root.join("artwork").join(format!("{id}.png")));
    }
    #[test]fn gif_validation_and_path(){
        let bytes=base64::Engine::decode(&base64::engine::general_purpose::STANDARD,"R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7").unwrap();
        assert!(validate_gif(&bytes).is_ok());assert!(validate_gif(b"GIF89a").is_err());assert!(read(Path::new("profile"),"/artwork/../state.gif").is_none());
    }
    #[test]fn favicon_rejects_non_png(){assert!(favicon(b"<svg onload='alert(1)'/>").is_none());}
}
