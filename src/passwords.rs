//! Manual local password vault. Secrets are stored in Windows Credential Manager;
//! Metadata stays separate. A user-selected login may fill its exact HTTPS origin only;
//! secrets never enter the browser UI, IPC messages, logs or the clipboard during autofill.
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Login{pub id:String,pub site:String,pub username:String}
#[cfg(windows)]fn entry(id:&str)->Result<keyring::Entry,String>{keyring::Entry::new("Velocity Browser",id).map_err(|e|e.to_string())}
#[cfg(windows)]pub fn save(id:&str,password:&str)->Result<(),String>{entry(id)?.set_password(password).map_err(|e|e.to_string())}
#[cfg(windows)]pub fn copy(id:&str)->Result<(),String>{let password=entry(id)?.get_password().map_err(|e|e.to_string())?;arboard::Clipboard::new().and_then(|mut c|c.set_text(password)).map_err(|e|e.to_string())}
#[cfg(windows)]pub fn remove(id:&str)->Result<(),String>{match entry(id)?.delete_credential(){Ok(())|Err(keyring::Error::NoEntry)=>Ok(()),Err(e)=>Err(e.to_string())}}
#[cfg(not(windows))]pub fn save(_: &str,_:&str)->Result<(),String>{Err("Requires Windows Credential Manager".into())}
#[cfg(not(windows))]pub fn copy(_: &str)->Result<(),String>{Err("Requires Windows Credential Manager".into())}
#[cfg(not(windows))]pub fn remove(_: &str)->Result<(),String>{Err("Requires Windows Credential Manager".into())}
#[cfg(windows)]pub fn configure(view:&wry::WebView,save:bool,autofill:bool)->Result<(),String>{use wry::WebViewExtWindows;use windows::core::Interface;use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings4;unsafe{let s=view.webview().Settings().and_then(|s|s.cast::<ICoreWebView2Settings4>()).map_err(|e|e.to_string())?;s.SetIsPasswordAutosaveEnabled(save).map_err(|e|e.to_string())?;s.SetIsGeneralAutofillEnabled(autofill).map_err(|e|e.to_string())}}
#[cfg(not(windows))]pub fn configure(_: &wry::WebView,_:bool,_:bool)->Result<(),String>{Err("Requires Windows WebView2".into())}

pub fn https_origin(raw:&str)->Option<String>{
    let u=url::Url::parse(raw).ok()?;
    if u.scheme()!="https"||u.host_str().is_none()||!u.username().is_empty()||u.password().is_some(){return None;}
    Some(u.origin().ascii_serialization())
}
#[cfg(windows)]
fn read_secret(id:&str)->Result<String,String>{entry(id)?.get_password().map_err(|_|"Could not read the selected login from Windows Credential Manager.".into())}
#[cfg(not(windows))]
fn read_secret(_: &str)->Result<String,String>{Err("Requires Windows Credential Manager.".into())}
// The caller must be the trusted browser shell, with an explicit account and field choice.
// No script runs automatically on navigation; no form is submitted by this helper.
pub fn fill_script(login:&Login,current_url:&str,field:&str)->Result<String,String>{
    if https_origin(current_url).as_deref()!=Some(login.site.as_str()){return Err("The current website does not match this saved login.".into());}
    let value=match field{"username"=>login.username.clone(),"password"=>read_secret(&login.id)?,_=>return Err("Unknown login field.".into())};
    if value.is_empty(){return Err("The selected field has no saved value.".into());}
    let payload=serde_json::json!({"origin":login.site,"url":current_url,"field":field,"value":value});
    Ok(format!("({})({payload})",FILL_JS))
}
const FILL_JS:&str=r#"function(p){
    'use strict';
    // Recheck the live document to prevent a queued fill crossing a navigation.
    if(window!==window.top || location.protocol!=='https:' || location.origin!==p.origin || location.href!==p.url)return false;
    const usable=e=>e instanceof HTMLInputElement && !e.disabled && !e.readOnly && e.getClientRects().length>0 && getComputedStyle(e).visibility==='visible' && getComputedStyle(e).display!=='none' && (!e.form || new URL(e.form.action||location.href,location.href).origin===p.origin);
    const token=e=>(e.getAttribute('autocomplete')||'').toLowerCase().split(/\s+/);
    const candidates=Array.from(document.querySelectorAll('input')).filter(usable);
    let list;
    if(p.field==='password'){
        list=candidates.filter(e=>e.type==='password'&&!token(e).includes('new-password')&&!/new|confirm|repeat/i.test(e.name+' '+e.id));
        const current=list.filter(e=>token(e).includes('current-password'));if(current.length)list=current;
    }else if(p.field==='username'){
        list=candidates.filter(e=>['text','email','tel'].includes(e.type)&&!token(e).includes('one-time-code'));
        const explicit=list.filter(e=>token(e).includes('username')||token(e).includes('email')||e.type==='email'||/user(name)?|login|email|identifier/i.test(e.name+' '+e.id));
        list=explicit;
    }else{return false;}
    const focused=list.find(e=>e===document.activeElement);
    const input=focused||(list.length===1?list[0]:null);
    if(!input||!usable(input)||location.origin!==p.origin||location.href!==p.url)return false;
    if(input.value && input.value!==p.value)return false;
    const setter=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set;
    setter.call(input,p.value);
    input.dispatchEvent(new Event('input',{bubbles:true}));
    input.dispatchEvent(new Event('change',{bubbles:true}));
    return true;
}"#;
#[cfg(test)] mod fill_tests{
    use super::*;
    #[test]fn strict_origin(){assert_eq!(https_origin("https://accounts.google.com/signin").as_deref(),Some("https://accounts.google.com"));assert!(https_origin("http://accounts.google.com/").is_none());assert!(https_origin("https://user@example.com/").is_none());}
    #[test]fn wrong_site_rejected_before_secret_read(){
        let l=Login{id:"missing".into(),site:"https://accounts.google.com".into(),username:"demo@example.com".into()};
        assert!(fill_script(&l,"https://accounts.google.com.example.org/","password").is_err());
        assert!(fill_script(&l,"https://accounts.google.com:8443/","password").is_err());
        let script=fill_script(&l,"https://accounts.google.com/signin","username").unwrap();assert!(script.contains("demo@example.com"));assert!(script.contains("location.href!==p.url"));
    }
}

 // Website messages are only untrusted focus hints. They cannot request or receive a secret.
 pub const FOCUS_JS:&str=r#"(()=>{
    if(window!==window.top || location.protocol!=='https:')return;
    let last=0;
    function hint(e){
        if(!e.isTrusted || document.hidden)return;
        const t=e.target;
        if(!(t instanceof HTMLInputElement)||t.disabled||t.readOnly)return;
        const a=(t.getAttribute('autocomplete')||'').toLowerCase();
        const login=t.type==='password'&&!a.includes('new-password')&&!/new|confirm|repeat/i.test(t.name+' '+t.id)
            || ['text','email','tel'].includes(t.type)&&!a.includes('one-time-code')&&(t.type==='email'||/username|email/.test(a)||/user(name)?|login|email|identifier/i.test(t.name+' '+t.id));
        if(!login||Date.now()-last<500)return;
        last=Date.now();
        try{window.ipc?.postMessage('velocity-login-focus');}catch{}
    }
    document.addEventListener('focusin',hint,true);
    document.addEventListener('click',hint,true);
 })();"#;
