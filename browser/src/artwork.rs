//! User-selected local artwork. Decode bounded raster files and save only re-encoded images.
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
#[cfg(windows)]
pub fn choose(dir:&Path,size:u32)->Result<Option<String>,String>{
    let Some(file)=rfd::FileDialog::new().set_title("Choose a local image").add_filter("Images",&["png","jpg","jpeg","webp","bmp","ico"]).pick_file() else{return Ok(None)};
    let f=fs::File::open(file).map_err(|e|e.to_string())?;
    let mut bytes=Vec::new();f.take(MAX_INPUT+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    if bytes.len() as u64>MAX_INPUT{return Err("Choose an image smaller than 20 MB.".into());}
    let bytes=raster(&bytes,size)?;
    fs::create_dir_all(dir.join("artwork")).map_err(|e|e.to_string())?;
    let id=uuid::Uuid::new_v4().to_string();
    fs::write(path(dir,&id).unwrap(),bytes).map_err(|e|e.to_string())?;
    Ok(Some(id))
}
#[cfg(not(windows))]
pub fn choose(_: &Path,_:u32)->Result<Option<String>,String>{Err("Local artwork selection requires Windows.".into())}
pub fn read(dir:&Path,uri_path:&str)->Option<Vec<u8>>{
    let id=uri_path.strip_prefix("/artwork/")?.strip_suffix(".png")?;
    let file=fs::File::open(path(dir,id)?).ok()?;
    let mut bytes=Vec::new();file.take(MAX_OUTPUT+1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64<=MAX_OUTPUT&&bytes.starts_with(b"\x89PNG\r\n\x1a\n")).then_some(bytes)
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
    #[test]fn favicon_rejects_non_png(){assert!(favicon(b"<svg onload='alert(1)'/>").is_none());}
}
