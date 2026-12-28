//! A single, view-local press when an enabled Skip control survives DOM clicks.
//! No global input, remote debugging endpoint or website-to-host input bridge.
use super::{wallpaper_foreground, App, Event};
use serde_json::{json, Value};
use std::{cell::Cell,time::{Duration, Instant}};
use webview2_com::{CallDevToolsProtocolMethodCompletedHandler as Handler,
    Microsoft::Web::WebView2::Win32::ICoreWebView2};
use windows::core::{w, HSTRING, PCWSTR};
use wry::{WebView, WebViewExtWindows};

#[derive(Clone,Debug)]
pub struct Target {
    id: u64,
    generation: u64,
    epoch: u64,
    url: String,
    started: Instant,
}

fn allowed(url: &str) -> bool {
    let Ok(u) = url::Url::parse(url) else { return false };
    u.scheme()=="https" && u.port().is_none() && u.username().is_empty() && u.password().is_none()
        && matches!(u.host_str(), Some("www.youtube.com"|"youtube.com"|"m.youtube.com"))
        && (u.path()=="/watch" || u.path().starts_with("/shorts/") || u.path().starts_with("/embed/"))
}

fn active(app: &App) -> Option<(&super::Tab, &WebView)> {
    if !app.ready || !app.disk.settings.control.youtube_skip || !app.panel.is_empty()
        || app.main_hidden || app.main_menu || app.omnibox || app.extension_popup.is_some()
        || app.detached.contains_key(&app.active) { return None }
    let t=app.tabs.get(app.index(app.active)?)?;
    if t.loading || t.pending || t.sleeping || !allowed(&t.data.url)
        || !wallpaper_foreground(app.window.as_ref()?) { return None }
    Some((t,t.view.as_ref()?))
}

fn same_view<'a>(app: &'a App, target: &Target) -> Option<&'a WebView> {
    let (t,v)=active(app)?;
    if t.id!=target.id || t.generation!=target.generation || t.navigation_epoch!=target.epoch
        || target.started.elapsed()>Duration::from_millis(750)
        || t.data.url!=target.url || v.url().ok().as_ref()!=Some(&target.url) { return None }
    Some(v)
}

// Reuse the existing foreground poll. The renderer can request a check only.
pub fn poll(app: &App) {
    let Some((t,v))=active(app) else {return};
    let target=Target{id:t.id,generation:t.generation,epoch:t.navigation_epoch,
        url:t.data.url.clone(),started:Instant::now()};
    let proxy=app.proxy.clone();
    let _=v.evaluate_script_with_callback(
        "Boolean(window.__velocitySkipPending && window.__velocitySkipPending())",
        move |s| {if s.trim()=="true" {let _=proxy.send_event(Event::VerifySkip(target.clone()));}});
}

fn call(core:&ICoreWebView2, method:PCWSTR, params:Value, done:impl FnOnce(Value)+'static) {
    let callback=Handler::create(Box::new(move |status,raw| {
        if status.is_ok() {
            if let Ok(result)=serde_json::from_str(&raw){done(result);}
        }
        Ok(())
    }));
    let args=HSTRING::from(params.to_string());
    unsafe {let _=core.CallDevToolsProtocolMethod(method,&args,&callback);}
}

pub fn verify(app:&App,target:Target) {
    let Some(view)=same_view(app,&target) else{return};
    // Bound checks in the host even if page code replaces the pending flag.
    thread_local! {static LAST: Cell<Option<Instant>> = const {Cell::new(None)};}
    if LAST.with(|last|{
        if last.get().is_some_and(|at|at.elapsed()<Duration::from_millis(1200)){return true;}
        last.set(Some(Instant::now()));false
    }){return;}
    let core=view.webview();
    let proxy=app.proxy.clone();
    // Do not use page-provided geometry. Evaluate a fixed probe in the main
    // frame's isolated world and discard the result on navigation or blur.
    call(&core.clone(),w!("Page.getFrameTree"),json!({}),move |tree|{
        let Some(frame)=tree.pointer("/frameTree/frame") else{return};
        if frame["url"].as_str()!=Some(target.url.split('#').next().unwrap_or_default()){return;}
        let Some(id)=frame["id"].as_str() else{return};
        let world=json!({"frameId":id,"worldName":"VelocitySkipControl"});
        call(&core.clone(),w!("Page.createIsolatedWorld"),world,move |ctx|{
            let Some(id)=ctx["executionContextId"].as_u64() else{return};
            let query=json!({"contextId":id,"returnByValue":true,"silent":true,
                "expression":include_str!("../ui/youtube-skip-target.js")});
            let started=Instant::now();
            call(&core,w!("Runtime.evaluate"),query,move |value|{
                let Some(pair)=value.pointer("/result/value").and_then(Value::as_array) else{return};
                if let [x,y]=pair.as_slice(){
                    if let (Some(x),Some(y))=(x.as_f64(),y.as_f64()){
                        let _=proxy.send_event(Event::PressSkip(target,started,x,y));
                    }
                }
            });
        });
    });
}

pub fn press(app:&App,target:Target,started:Instant,x:f64,y:f64) {
    let Some(view)=same_view(app,&target) else{return};
    if started.elapsed()>Duration::from_millis(100) || !(0.0..32768.0).contains(&x)
        || !(0.0..32768.0).contains(&y){return;}
    let core=view.webview();
    for (kind,buttons) in [("mousePressed",1),("mouseReleased",0)] {
        let params=json!({"type":kind,"x":x,"y":y,"button":"left","buttons":buttons,"clickCount":1});
        call(&core,w!("Input.dispatchMouseEvent"),params,|_|{});
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_youtube_playback_pages() {
        assert!(allowed("https://www.youtube.com/watch?v=abc"));
        for url in ["https://youtube.com.example.org/watch","http://www.youtube.com/watch",
            "https://youtube.com:444/watch","https://www.youtube.com/account","https://example.com/embed/x"] {
            assert!(!allowed(url));
        }
    }
}
