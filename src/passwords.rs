//! Manual local password vault. Secrets are stored in Windows Credential Manager;
//! website metadata is stored separately. Never send stored passwords to webviews.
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
