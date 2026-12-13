//! Native child-window clipping: browser chrome overlays a website without resizing it.
//! Coordinates originate only in the trusted local interface, not website content.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxPx { pub left:i32, pub top:i32, pub right:i32, pub bottom:i32 }
pub fn physical(rect:[f64;4], scale:f64, width:i32, height:i32)->Option<BoxPx>{
    if !rect.iter().all(|x|x.is_finite()) || !scale.is_finite() || scale<=0. {return None;}
    let [x,y,r,b]=rect;
    let left=(x*scale).floor().clamp(0.,width as f64) as i32;
    let top=(y*scale).floor().clamp(0.,height as f64) as i32;
    let right=(r*scale).ceil().clamp(0.,width as f64) as i32;
    let bottom=(b*scale).ceil().clamp(0.,height as f64) as i32;
    (right>left && bottom>top).then_some(BoxPx{left,top,right,bottom})
}
#[cfg(windows)]
mod native {
    use super::*;
    use wry::{WebView,WebViewExtWindows};
    use windows::Win32::{Graphics::Gdi::{CreateRectRgn,CombineRgn,DeleteObject,SetWindowRgn,RGN_OR},UI::WindowsAndMessaging::{SetWindowPos,HWND_TOP,SWP_NOMOVE,SWP_NOSIZE,SWP_NOACTIVATE}};
    pub fn raise(v:&WebView){unsafe{let _=SetWindowPos(v.hwnd(),Some(HWND_TOP),0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE);}}
    pub fn apply(chrome:&WebView, page:Option<&WebView>, boxes:&[BoxPx])->bool{unsafe{
        let hwnd=chrome.hwnd();
        if page.is_none(){let _=SetWindowRgn(hwnd,None,true);raise(chrome);return true;}
        let region=CreateRectRgn(0,0,0,0);
        if region.0.is_null(){let _=SetWindowRgn(hwnd,None,true);if let Some(v)=page{raise(v);}return false;}
        for b in boxes {
            let part=CreateRectRgn(b.left,b.top,b.right,b.bottom);
            if part.0.is_null(){let _=DeleteObject(region.into());let _=SetWindowRgn(hwnd,None,true);if let Some(v)=page{raise(v);}return false;}
            let result=CombineRgn(Some(region),Some(region),Some(part),RGN_OR);
            let _=DeleteObject(part.into());
            if result.0==0 {let _=DeleteObject(region.into());let _=SetWindowRgn(hwnd,None,true);if let Some(v)=page{raise(v);}return false;}
        }
        // On success Windows owns the region. Never delete it ourselves.
        if SetWindowRgn(hwnd,Some(region),true)==0 {let _=DeleteObject(region.into());let _=SetWindowRgn(hwnd,None,true);if let Some(v)=page{raise(v);}return false;}
        raise(chrome);true
    }}
}
#[cfg(windows)] pub use native::apply;
#[cfg(not(windows))] pub fn apply(_: &wry::WebView,_:Option<&wry::WebView>,_:&[BoxPx])->bool{false}
#[cfg(test)] mod tests{use super::*;#[test]fn dpi_and_clip(){assert_eq!(physical([4.,40.,304.,500.],1.25,1000,600),Some(BoxPx{left:5,top:50,right:380,bottom:600}));assert_eq!(physical([0.,0.,0.,1.],1.,100,100),None);assert!(physical([0.,0.,f64::NAN,1.],1.,100,100).is_none());assert_eq!(physical([-20.,-5.,120.,200.],1.,100,100),Some(BoxPx{left:0,top:0,right:100,bottom:100}));}}
