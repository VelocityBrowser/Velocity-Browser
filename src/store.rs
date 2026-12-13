//! Fetch a CRX3 from Google's update service, verify its developer signature and
//! ID, then unpack into a unique local folder for explicit permission review.
use std::{fs,io::{Cursor,Read},path::{Path,PathBuf},time::Duration};
use prost::Message;
use sha2::{Digest,Sha256};
use rsa::{pkcs8::DecodePublicKey, signature::Verifier};
use base64::Engine;
use crate::extensions::{Manifest,inspect};
const LIMIT:usize=64*1024*1024;
#[derive(Clone,PartialEq,Message)]struct Proof{#[prost(bytes,tag="1")]key:Vec<u8>,#[prost(bytes,tag="2")]sig:Vec<u8>}
#[derive(Clone,PartialEq,Message)]struct Header{#[prost(message,repeated,tag="2")]rsa:Vec<Proof>,#[prost(message,repeated,tag="3")]ecdsa:Vec<Proof>,#[prost(bytes,tag="10000")]signed:Vec<u8>}
#[derive(Clone,PartialEq,Message)]struct Signed{#[prost(bytes,tag="1")]id:Vec<u8>}
fn valid_id(s:&str)->bool{s.len()==32&&s.bytes().all(|b|(b'a'..=b'p').contains(&b))}
pub fn id_from(s:&str)->Result<String,String>{let s=s.trim();if valid_id(s){return Ok(s.into())}let u=url::Url::parse(s).map_err(|_|"Paste a Chrome Web Store listing URL or its 32-letter ID.")?;if u.scheme()!="https"||u.host_str()!=Some("chromewebstore.google.com")||!u.path().starts_with("/detail/"){return Err("Use an official Chrome Web Store listing URL.".into())}u.path_segments().and_then(|mut x|x.find(|p|valid_id(p))).map(str::to_owned).ok_or("No extension ID found in listing URL.".into())}
fn key_id(k:&[u8])->String{Sha256::digest(k)[..16].iter().flat_map(|b|[char::from(b'a'+(b>>4)),char::from(b'a'+(b&15))]).collect()}
fn verify<'a>(data:&'a[u8],expected:Option<&str>)->Result<(&'a[u8],String,Vec<u8>),String>{
 if data.len()<12||&data[..4]!=b"Cr24"||u32::from_le_bytes(data[4..8].try_into().unwrap())!=3{return Err("Only signed CRX3 packages are supported.".into())}
 let n=u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;if n>1024*1024||12+n>=data.len(){return Err("Invalid CRX header length.".into())}
 let h=Header::decode(&data[12..12+n]).map_err(|_|"Invalid CRX header")?;let d=Signed::decode(h.signed.as_slice()).map_err(|_|"Invalid signed data")?;if d.id.len()!=16{return Err("Invalid signed extension ID".into())}
 let id:String=d.id.iter().flat_map(|b|[char::from(b'a'+(b>>4)),char::from(b'a'+(b&15))]).collect();if expected.is_some_and(|x|x!=id){return Err("Downloaded extension ID does not match the requested listing.".into())}
 let archive=&data[12+n..];let mut msg=b"CRX3 SignedData\0".to_vec();msg.extend((h.signed.len() as u32).to_le_bytes());msg.extend(&h.signed);msg.extend(archive);
 for p in h.rsa{if key_id(&p.key)!=id{continue}if let (Ok(k),Ok(sig))=(rsa::RsaPublicKey::from_public_key_der(&p.key),rsa::pkcs1v15::Signature::try_from(p.sig.as_slice())){if rsa::pkcs1v15::VerifyingKey::<Sha256>::new(k).verify(&msg,&sig).is_ok(){return Ok((archive,id,p.key))}}}
 for p in h.ecdsa{if key_id(&p.key)!=id{continue}if let (Ok(k),Ok(sig))=(p256::ecdsa::VerifyingKey::from_public_key_der(&p.key),p256::ecdsa::Signature::from_der(&p.sig)){if k.verify(&msg,&sig).is_ok(){return Ok((archive,id,p.key))}}}
 Err("CRX developer signature verification failed.".into())
}
fn unpack(data:&[u8],expected:Option<&str>,root:&Path)->Result<Manifest,String>{
 let (payload,id,key)=verify(data,expected)?;let mut zip=zip::ZipArchive::new(Cursor::new(payload)).map_err(|e|e.to_string())?;if zip.len()>20000{return Err("Too many archive entries.".into())}
 let dest=root.join(format!("{}-{}",id,uuid::Uuid::new_v4()));fs::create_dir_all(root).map_err(|e|e.to_string())?;fs::create_dir(&dest).map_err(|e|e.to_string())?;
 let result=(||{let mut total=0u64;for i in 0..zip.len(){let mut z=zip.by_index(i).map_err(|e|e.to_string())?;let path=z.enclosed_name().ok_or("Unsafe archive path")?;for c in path.components(){let std::path::Component::Normal(c)=c else{return Err("Unsafe archive path".into())};let name=c.to_str().ok_or("Invalid filename")?;let stem=name.split('.').next().unwrap_or("").to_ascii_uppercase();if name.contains(':')||name.contains('\\')||name.ends_with('.')||name.ends_with(' ')||matches!(stem.as_str(),"CON"|"PRN"|"AUX"|"NUL"|"COM1"|"COM2"|"COM3"|"COM4"|"COM5"|"COM6"|"COM7"|"COM8"|"COM9"|"LPT1"|"LPT2"|"LPT3"|"LPT4"|"LPT5"|"LPT6"|"LPT7"|"LPT8"|"LPT9"){return Err("Unsafe Windows filename".into())}}
 if path.starts_with("_metadata"){continue}if z.unix_mode().is_some_and(|m|m&0o170000==0o120000){return Err("Archive symlinks are not supported".into())}let out=dest.join(path);if z.is_dir(){fs::create_dir_all(out).map_err(|e|e.to_string())?;continue}total=total.checked_add(z.size()).ok_or("Archive too large")?;if total>256*1024*1024{return Err("Unpacked extension exceeds 256 MB".into())}fs::create_dir_all(out.parent().ok_or("Invalid output path")?).map_err(|e|e.to_string())?;let mut f=fs::OpenOptions::new().write(true).create_new(true).open(out).map_err(|e|e.to_string())?;let size=z.size();let copied=std::io::copy(&mut z.take(size+1),&mut f).map_err(|e|e.to_string())?;if copied!=size{return Err("Invalid archive entry size".into())}}
 let path=dest.join("manifest.json");if fs::metadata(&path).map_err(|e|e.to_string())?.len()>1024*1024{return Err("Manifest too large".into())}let mut v:serde_json::Value=serde_json::from_slice(&fs::read(&path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;if !v.is_object(){return Err("Invalid manifest".into())}v["key"]=serde_json::Value::String(base64::engine::general_purpose::STANDARD.encode(key));fs::write(path,serde_json::to_vec_pretty(&v).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;inspect(&dest)})();if result.is_err(){let _=fs::remove_dir_all(&dest);}result
}
pub fn download(s:&str,dir:&Path)->Result<Manifest,String>{let id=id_from(s)?;let mut u=url::Url::parse("https://clients2.google.com/service/update2/crx").unwrap();u.query_pairs_mut().append_pair("response","redirect").append_pair("prod","chromium").append_pair("prodversion","143.0.7499.41").append_pair("acceptformat","crx3").append_pair("x",&format!("id={id}&installsource=ondemand&uc"));let agent:ureq::Agent=ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).https_only(true).build().into();let mut response=agent.get(u.as_str()).call().map_err(|e|format!("Google download failed: {e}. Try a trusted local CRX or unpacked folder."))?;let mut data=Vec::new();response.body_mut().as_reader().take((LIMIT+1) as u64).read_to_end(&mut data).map_err(|e|e.to_string())?;if data.len()>LIMIT{return Err("Download exceeds 64 MB.".into())}unpack(&data,Some(&id),&dir.join("managed-extensions"))}
pub fn local(path:&Path,dir:&Path)->Result<Manifest,String>{let f=fs::File::open(path).map_err(|e|e.to_string())?;let mut data=Vec::new();f.take((LIMIT+1) as u64).read_to_end(&mut data).map_err(|e|e.to_string())?;if data.len()>LIMIT{return Err("Package exceeds 64 MB.".into())}unpack(&data,None,&dir.join("managed-extensions"))}
#[cfg(windows)]pub fn choose()->Option<PathBuf>{rfd::FileDialog::new().add_filter("Signed Chrome extension",&["crx"]).pick_file()}
#[cfg(not(windows))]pub fn choose()->Option<PathBuf>{None}
#[cfg(test)]mod tests{use super::*;#[test]fn ids(){let id="abcdefghijklmnopabcdefghijklmnop";assert_eq!(id_from(id).unwrap(),id);assert_eq!(id_from(&format!("https://chromewebstore.google.com/detail/test/{id}")).unwrap(),id);assert!(id_from(&format!("https://example.com/detail/{id}")).is_err());assert!(verify(b"bad",None).is_err());}}
