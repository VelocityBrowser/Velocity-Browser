//! BeanCat clip compiled into Velocity; no external media or profile files.
use std::borrow::Cow;
use wry::http::{Request,Response,Method};
static CLIP:&[u8]=include_bytes!("../assets/beancat.mp4");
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
pub fn response<T>(request:&Request<T>)->Response<Cow<'static,[u8]>>{
    let empty=|status:u16|Response::builder().status(status).header("Cache-Control","no-store").body(Cow::Borrowed(&b""[..])).expect("static media response");
    if request.method()!=Method::GET&&request.method()!=Method::HEAD{return empty(405);}
    let len=CLIP.len() as u64;
    if len<12||&CLIP[4..8]!=b"ftyp"{return empty(500);}
    let range_header=request.headers().get("Range");
    let (start,end)=match range_header{
        None=>(0,len-1),
        Some(value)=>match value.to_str().ok().and_then(|s|range(s,len)){
            Some(r)=>r,None=>return Response::builder().status(416).header("Content-Range",format!("bytes */{len}")).header("Cache-Control","no-store").body(Cow::Borrowed(&b""[..])).expect("range response")
        }
    };
    let size=end-start+1;
    let body=if request.method()==Method::HEAD{&b""[..]}else{&CLIP[start as usize..=end as usize]};
    let mut out=Response::builder().status(if range_header.is_some(){206}else{200}).header("Content-Type","video/mp4").header("Content-Length",size.to_string()).header("Accept-Ranges","bytes").header("Cache-Control","no-store").header("X-Content-Type-Options","nosniff");
    if range_header.is_some(){out=out.header("Content-Range",format!("bytes {start}-{end}/{len}"));}
    out.body(Cow::Borrowed(body)).expect("media response")
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn ranges(){assert_eq!(range("bytes=0-9",100),Some((0,9)));assert_eq!(range("bytes=90-",100),Some((90,99)));assert_eq!(range("bytes=-10",100),Some((90,99)));assert_eq!(range("bytes=90-999",100),Some((90,99)));assert_eq!(range("bytes=100-",100),None);assert_eq!(range("bytes=9-2",100),None);assert_eq!(range("bytes=0-1,4-5",100),None);}
}

#[cfg(test)]mod bundled_tests{
 use super::*;
 #[test]fn clip_response(){
  assert_eq!(CLIP.len(),2666678);
  let request=Request::builder().uri("/media/beancat.mp4").body(()).unwrap();
  let result=response(&request);assert_eq!(result.status(),200);assert_eq!(result.headers()["Content-Type"],"video/mp4");assert_eq!(result.body().as_ref(),CLIP);
  let request=Request::builder().uri("/media/beancat.mp4").header("Range","bytes=4-7").body(()).unwrap();
  let result=response(&request);assert_eq!(result.status(),206);assert_eq!(result.body().as_ref(),b"ftyp");
  let request=Request::builder().method("HEAD").uri("/media/beancat.mp4").body(()).unwrap();
  assert!(response(&request).body().is_empty());
 }
}
