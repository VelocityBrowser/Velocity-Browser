//! Bounded passive resource loading. No page scripts or local-file access.
use std::{collections::BTreeMap,io::{Cursor,Read},time::{Instant,Duration}};
use eframe::egui::ColorImage;
use reqwest::blocking::Client;
use url::Url;
use crate::engine;
const MAX_IMAGE_BYTES:usize=3_000_000;
const MAX_PIXELS:usize=2_500_000;

fn download(client:&Client,base:&Url,raw:&str,limit:usize,deadline:Instant)->Option<(Vec<u8>,String)>{
    let u=base.join(raw).ok()?;
    if !super::allowed(&u)|| (base.scheme()=="https"&&u.scheme()!="https"){return None;}
    // No access to local files; only same-origin or public remote HTTPS/HTTP resources.
    // A page cannot use the preview to perform arbitrary cross-origin subresource requests.
    if u.origin()!=base.origin(){return None;}
    let remaining=deadline.checked_duration_since(Instant::now())?.min(Duration::from_secs(5));
    let response=client.get(u).timeout(remaining).send().ok()?.error_for_status().ok()?;
    if response.url().origin()!=base.origin(){return None;}
    let mime=response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v|v.to_str().ok()).unwrap_or("").to_ascii_lowercase();
    if response.content_length().is_some_and(|n|n>limit as u64){return None;}
    let mut bytes=vec![];response.take(limit as u64+1).read_to_end(&mut bytes).ok()?;
    if bytes.len()>limit{return None;}
    Some((bytes,mime))
}
fn raster(bytes:&[u8])->Option<ColorImage>{
    let mut reader=image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits=image::Limits::default();limits.max_image_width=Some(2048);limits.max_image_height=Some(2048);limits.max_alloc=Some(48*1024*1024);reader.limits(limits);
    let img=reader.decode().ok()?.into_rgba8();let size=[img.width() as usize,img.height() as usize];
    if size[0]*size[1]>MAX_PIXELS{return None;}
    Some(ColorImage::from_rgba_unmultiplied(size,img.as_raw()))
}
fn svg(bytes:&[u8])->Option<ColorImage>{
    // Static SVG only. Disable nested/external image resolution, including local paths.
    if bytes.len()>400_000{return None;}
    let mut opts=resvg::usvg::Options::default();
    opts.image_href_resolver.resolve_string=Box::new(|_,_|None);
    opts.image_href_resolver.resolve_data=Box::new(|_,_,_|None);
    let tree=resvg::usvg::Tree::from_data(bytes,&opts).ok()?;
    let size=tree.size();let scale=(1024.0_f32/size.width()).min(1024.0_f32/size.height()).min(1.);
    let w=(size.width()*scale).ceil().max(1.) as u32;let h=(size.height()*scale).ceil().max(1.) as u32;
    let mut pix=resvg::tiny_skia::Pixmap::new(w,h)?;
    resvg::render(&tree,resvg::tiny_skia::Transform::from_scale(scale,scale),&mut pix.as_mut());
    Some(ColorImage::from_rgba_premultiplied([w as usize,h as usize],pix.data()))
}
pub fn icon() -> Option<ColorImage> {
    raster(include_bytes!("../../browser/assets/velocity.ico"))
}
pub fn load(_client:&Client,base:&Url,root:&engine::Node)->(BTreeMap<String,String>,BTreeMap<String,ColorImage>){
    let deadline=Instant::now()+Duration::from_secs(18);
    // Subresource redirects are disabled so a same-origin URL cannot redirect to another host.
    let Ok(client)=Client::builder().redirect(reqwest::redirect::Policy::none()).connect_timeout(Duration::from_secs(4)).user_agent("VelocityEngine/0.0.5").build() else {return (BTreeMap::new(),BTreeMap::new());};
    let mut css=BTreeMap::new();let mut images=BTreeMap::new();
    for href in engine::resource_urls(root,"link","href").into_iter().take(12){
        if let Some((b,mime))=download(&client,base,&href,400_000,deadline){if mime.starts_with("text/css")||mime.is_empty(){css.insert(href,String::from_utf8_lossy(&b).into_owned());}}
    }
    let mut pixels=0;
    for src in engine::resource_urls(root,"img","src").into_iter().take(24){
        if let Some((b,mime))=download(&client,base,&src,MAX_IMAGE_BYTES,deadline){
            let img=if mime.contains("svg")||src.split('?').next().is_some_and(|s|s.ends_with(".svg")){svg(&b)}else{raster(&b)};
            if let Some(img)=img{let n=img.size[0]*img.size[1];if pixels+n>8_000_000{continue;}pixels+=n;images.insert(src,img);}
        }
    }
    (css,images)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_velocity_icon_decodes() {
        let img = icon().expect("bundled Velocity icon should decode");
        assert!(img.size[0] > 0 && img.size[1] > 0);
    }
    #[test]
    fn static_svg_decodes() {
        let img = svg(br#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="16"><rect width="32" height="16" fill="red"/></svg>"#).expect("static SVG should decode");
        assert_eq!(img.size, [32, 16]);
    }
}
