// A separate, unprivileged website view in the same browsing profile. No shell
// protocol or IPC bridge, and no renderer until the user opens the panel.
use super::{App, Event, NewWindowResponse, PhysicalPosition, PhysicalSize, Rect, Url,
            WebView, WebViewBuilder, control, layer};
#[cfg(windows)]
use wry::WebViewBuilderExtWindows;
use std::cell::Cell;

pub const HOME: &str = "https://open.spotify.com/";
pub const HEADER: f64 = 44.0;

pub struct Panel {
    pub view: WebView,
    pub expanded: bool,
    pub id: u64,
    pub wide: bool,
    zoom: Cell<f64>,
    shown: Cell<bool>,
}

impl Panel {
    pub fn fit(&self, width:u32, scale:f64) {
        let z=fit_zoom(width,scale);
        if self.zoom.get()!=z && self.view.zoom(z).is_ok() { self.zoom.set(z); }
    }
    pub fn show(&self, on: bool) {
        if on != self.shown.get() && self.view.set_visible(on).is_ok() { self.shown.set(on); }
    }
}

// Use the same CSS width on normal and compact frames. Round the absolute
// edges, so even a fractional desktop scale cannot leave a gap between views.
fn right(width: u32, scale: f64, rail: f64, wide:bool) -> u32 {
    let window=width as f64/scale;
    let available=(window-rail-16.0).max(0.0);
    let logical=if wide {available} else {(window*0.46).clamp(760.0,960.0).min(available)};
    (((rail + logical)*scale).round() as u32).min(width.saturating_sub(1))
}

// Give the desktop player space for the library, content and playback bar.
// Step down in 1% increments so tiny window changes do not repeatedly rezoom.
fn fit_zoom(width:u32,scale:f64)->f64 {
    ((width as f64/scale/1080.0*100.0).floor()/100.0).clamp(0.5,1.0)
}

pub fn host(raw: &str) -> Option<&'static str> {
    let u=Url::parse(raw).ok()?;
    if u.scheme()!="https" || !u.username().is_empty() || u.password().is_some() || u.port().is_some() {
        return None;
    }
    match u.host_str()? {
        "open.spotify.com" => Some("open.spotify.com"),
        "accounts.spotify.com" => Some("accounts.spotify.com"),
        _=> None
    }
}

impl App {
    pub fn spotify_visible(&self) -> bool {
        self.disk.settings.sidebar && self.site_fullscreen.is_none()
            && self.spotify.as_ref().is_some_and(|d| d.expanded)
    }

    pub fn spotify_bounds(&self, width:u32, height:u32, scale:f64) -> Rect {
        let left = (self.frame_side()*scale).round() as u32;
        let x = right(width,scale,self.frame_side(),self.spotify.as_ref().is_some_and(|d|d.wide));
        let y = ((self.frame_top()+HEADER)*scale).round() as u32;
        Rect {position:PhysicalPosition::new(left as i32,y as i32).into(),
            size:PhysicalSize::new(x.saturating_sub(left).max(1),height.saturating_sub(y).max(1)).into()}
    }

    fn create_spotify(&mut self) -> Result<Panel, String> {
        let w=self.window.as_ref().ok_or("Window unavailable")?;
        let sz=w.inner_size();
        let r=self.spotify_bounds(sz.width,sz.height,w.scale_factor());
        let (p,q,loaded)=(self.proxy.clone(),self.proxy.clone(),self.proxy.clone());
        let id=self.next; self.next+=1;
        let builder=WebViewBuilder::new_with_web_context(&mut self.context);
        #[cfg(windows)]
        let builder=builder.with_additional_browser_args("").with_browser_extensions_enabled(true);
        let view=builder.with_background_color((18,18,18,255))
            .with_bounds(r).with_visible(false).with_focused(false)
            .with_url("about:blank")
            .with_navigation_handler(move |url| {
                if url=="about:blank" || host(&url).is_some() { return true; }
                if url.starts_with("https://") && super::allowed(&url) {
                    let _=p.send_event(Event::SpotifyExternal(id,url));
                }
                false
            })
            .with_new_window_req_handler(move |url,_| {
                if url.starts_with("https://") && super::allowed(&url) {
                    let _=q.send_event(Event::SpotifyExternal(id,url));
                }
                NewWindowResponse::Deny
            })
            .with_download_started_handler(|_,_|false)
            .with_on_page_load_handler(move |_,_|{let _=loaded.send_event(Event::SpotifyChanged(id));})
            .build_as_child(w).map_err(|e|e.to_string())?;
        control::install(&view,self.filter.clone(),Default::default()).map_err(|e|e.to_string())?;
        super::passwords::configure(&view,self.disk.settings.password_autosave,self.disk.settings.general_autofill)
            .map_err(|e|e.to_string())?;
        view.load_url(HOME).map_err(|e|e.to_string())?;
        Ok(Panel{view,expanded:true,id,wide:false,zoom:Cell::new(0.0),shown:Cell::new(false)})
    }

    pub fn spotify_action(&mut self, action: &str) {
        match action {
            "toggle" if self.disk.settings.sidebar => {
                if let Some(d)=&mut self.spotify { d.expanded=!d.expanded; }
                else {
                    match self.create_spotify() {
                        Ok(d)=>self.spotify=Some(d),
                        Err(e)=>{
                            super::startup_log(&self.dir,&format!("Spotify panel unavailable: {e}"));
                            self.notice="Spotify panel unavailable. Try opening Spotify in a tab.".into();
                            self.sync();
                            return;
                        }
                    }
                }
            }
            "width"=>if let Some(d)=&mut self.spotify {d.wide=!d.wide;},
            "close"=>self.spotify=None,
            "hide"=>if let Some(d)=&mut self.spotify {d.expanded=false;},
            "reload"=>{if let Some(d)=&self.spotify{let _=d.view.reload();}return;}
            "back"=>{if let Some(d)=&self.spotify{
                if d.view.can_go_back().unwrap_or(false){let _=d.view.go_back();}
                else {let _=d.view.load_url(HOME);}
            }return;}
            "tab"=>{
                let url=self.spotify.as_ref().and_then(|d|d.view.url().ok())
                    .filter(|s|host(s)==Some("open.spotify.com")).unwrap_or_else(||HOME.into());
                if self.tabs.len()>=super::TAB_LIMIT{return;}
                self.spotify=None;
                self.resize();
                self.new_tab(url);self.schedule_session_save();self.sync();return;
            }
            _=>return,
        }
        self.resize();self.sync();
    }

    // Clip the shell around the real Spotify child. Its controls and flyouts
    // remain native hit targets, including while the main pane is a new tab.
    pub fn spotify_layer<'a>(&'a self, boxes:&mut Vec<layer::BoxPx>, page:Option<&'a WebView>,
                              width:i32, height:i32, scale:f64) -> Option<&'a WebView> {
        let Some(d)=&self.spotify else{return page;};
        let open=self.spotify_visible();
        d.show(open);
        if !open { return page; }
        // Above the current tab, below the trusted frame and its popup regions.
        layer::raise(&d.view);
        let edge=right(width.max(0) as u32,scale,self.frame_side(),d.wide) as i32;
        let bottom=((self.frame_top()+HEADER)*scale).round() as i32;
        boxes.push(layer::BoxPx{left:0,top:0,right:edge,bottom:bottom.min(height)});
        if page.is_none(){
            boxes.push(layer::BoxPx{left:edge,top:0,right:width,bottom:height});
        }
        page.or(Some(&d.view))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panel_is_limited_to_spotify_over_https(){
        assert!(host(HOME).is_some());
        assert!(host("https://accounts.spotify.com/login").is_some());
        for bad in ["http://open.spotify.com/","https://open.spotify.com.evil.org/",
                    "https://open.spotify.com@evil.org/","https://user@open.spotify.com/",
                    "https://open.spotify.com:444/","file:///a","javascript:void(0)"] {
            assert!(host(bad).is_none());
        }
    }
    #[test]
    fn overlay_fits_desktop_player_without_changing_tab_bounds(){
        for scale in [1.0,1.25,1.5,2.0] {
            for rail in [42.0,54.0] {
                for logical in [720.0,900.0,1024.0,1440.0,1920.0,3840.0] {
                    let width=(logical*scale) as u32;
                    let narrow=right(width,scale,rail,false);
                    let wide=right(width,scale,rail,true);
                    assert!(narrow<=wide && wide<width);
                    for edge in [narrow,wide] {
                        let px=edge-(rail*scale).round() as u32;
                        assert!(px as f64 / scale / fit_zoom(px,scale)>=1079.99);
                    }
                }
            }
        }
        assert_eq!(right(1920,1.0,54.0,false),937);
        assert_eq!(fit_zoom(1200,1.0),1.0);
    }
}
