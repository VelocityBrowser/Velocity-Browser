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
// Keep extension actions under the toolbar, aligned with the selected icon.
pub fn extension_rect(width:i32,height:i32,scale:f64,toolbar:f64,anchor:f64,desired:[u32;2])->BoxPx{
    let scale=if scale.is_finite()&&scale>0.{scale}else{1.};
    let width=width.max(1);let height=height.max(1);
    let gap=(8.*scale).ceil() as i32;
    let top=((toolbar+6.)*scale).round().clamp(0.,(height-1) as f64) as i32;
    let available_w=(width-2*gap).max(1);
    let available_h=(height-top-gap).max(1);
    let w=((desired[0].clamp(240,800) as f64*scale).round() as i32).clamp(1,available_w);
    let h=((desired[1].clamp(120,600) as f64*scale).round() as i32).clamp(1,available_h);
    let inset=if anchor.is_finite(){anchor.max(8.)}else{16.};
    let left=(width-(inset*scale).round().clamp(0.,width as f64) as i32-w).clamp(gap.min(width-w),(width-gap-w).max(gap.min(width-w)));
    BoxPx{left,top,right:left+w,bottom:top+h}
}
#[cfg(test)] mod extension_geometry_tests{
    use super::*;
    #[test]fn anchored_and_bounded(){
        assert_eq!(extension_rect(1920,1080,1.,91.,30.,[420,250]),BoxPx{left:1470,top:97,right:1890,bottom:347});
        let r=extension_rect(500,350,1.25,91.,500.,[800,600]);assert!(r.left>=0&&r.right<=500&&r.bottom<=350&&r.top>=121);
        let r=extension_rect(1,1,1.,91.,f64::NAN,[0,0]);assert_eq!(r,BoxPx{left:0,top:0,right:1,bottom:1});
    }
}
#[cfg(windows)]
mod native {
    use super::*;
    use wry::{Rect,WebView,WebViewExtWindows};
    use windows::Win32::{Foundation::RECT,Graphics::Gdi::{CreateRectRgn,CombineRgn,DeleteObject,SetWindowRgn,RGN_OR},UI::WindowsAndMessaging::{SetWindowPos,HWND_TOP,SWP_NOMOVE,SWP_NOSIZE,SWP_NOACTIVATE,SWP_NOZORDER}};
    // Wry's regular resize uses an asynchronous HWND position update. Fullscreen
    // must move the child and controller together in monitor-physical pixels.
    pub fn fullscreen_bounds(v:&WebView,bounds:Rect){
        let _=v.set_bounds(bounds);
        let size=bounds.size.to_physical::<i32>(1.0);
        unsafe{
            let _=SetWindowPos(v.hwnd(),None,0,0,size.width,size.height,SWP_NOACTIVATE|SWP_NOZORDER);
            let _=v.controller().SetBounds(RECT{left:0,top:0,right:size.width,bottom:size.height});
        }
    }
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
#[cfg(windows)] pub use native::{apply,raise,fullscreen_bounds};
#[cfg(not(windows))] pub fn fullscreen_bounds(v:&wry::WebView,bounds:wry::Rect){let _=v.set_bounds(bounds);}
#[cfg(not(windows))] pub fn raise(_: &wry::WebView){}
#[cfg(not(windows))] pub fn apply(_: &wry::WebView,_:Option<&wry::WebView>,_:&[BoxPx])->bool{false}
#[cfg(test)] mod tests{use super::*;#[test]fn dpi_and_clip(){assert_eq!(physical([4.,40.,304.,500.],1.25,1000,600),Some(BoxPx{left:5,top:50,right:380,bottom:600}));assert_eq!(physical([0.,0.,0.,1.],1.,100,100),None);assert!(physical([0.,0.,f64::NAN,1.],1.,100,100).is_none());assert_eq!(physical([-20.,-5.,120.,200.],1.,100,100),Some(BoxPx{left:0,top:0,right:100,bottom:100}));}}
