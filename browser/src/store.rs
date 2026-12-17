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
use crate::extensions::valid_id;
pub fn id_from(s:&str)->Result<String,String>{let s=s.trim();if valid_id(s){return Ok(s.into())}let u=url::Url::parse(s).map_err(|_|"Paste a Chrome Web Store listing URL or its 32-letter ID.")?;if u.scheme()!="https"||!u.username().is_empty()||u.password().is_some()||u.port().is_some()||!(matches!((u.host_str(),u.path()),(Some("chromewebstore.google.com"),p) if p.starts_with("/detail/"))||matches!((u.host_str(),u.path()),(Some("chrome.google.com"),p) if p.starts_with("/webstore/detail/"))){return Err("Use an official Chrome Web Store listing URL.".into())}u.path_segments().and_then(|mut x|x.find(|p|valid_id(p))).map(str::to_owned).ok_or("No extension ID found in listing URL.".into())}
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
fn engine_version(version:Option<&str>)->&str{
    version.filter(|v|v.len()<=40&&v.split('.').count()==4&&v.split('.').all(|p|!p.is_empty()&&p.bytes().all(|b|b.is_ascii_digit()))).unwrap_or("143.0.7499.41")
}
fn download_url(id:&str,version:&str,product:&str)->url::Url{
    let mut u=url::Url::parse("https://clients2.google.com/service/update2/crx").unwrap();
    u.query_pairs_mut().append_pair("response","redirect").append_pair("prod",product)
        .append_pair("prodversion",version).append_pair("acceptformat","crx3")
        .append_pair("x",&format!("id={id}&installsource=ondemand&uc"));
    u
}
// Only official listings can trigger the automatic Store installer. A download
// offered on another website is still an ordinary user-controlled file download.
fn official_package_url(raw:&str)->Option<url::Url>{
    if raw.len()>16384{return None;}
    let u=url::Url::parse(raw).ok()?;
    if u.scheme()!="https"||!u.username().is_empty()||u.password().is_some()||u.port().is_some(){return None;}
    let host=u.host_str()?;
    let official=matches!(host,"clients2.google.com"|"clients4.google.com"|"clients2.googleusercontent.com"|"clients4.googleusercontent.com"|"chromewebstore.google.com"|"chrome.google.com")
        ||host.ends_with(".gvt1.com");
    let package=u.path().to_ascii_lowercase().ends_with(".crx")||u.path().starts_with("/crx/blobs/")||u.path()=="/service/update2/crx";
    (official&&package).then_some(u)
}
// The URL may be a blob or a new CDN endpoint. Never fetch an unknown URL:
// retrieve the signed package for the trusted listing ID instead.
pub fn store_download_request(source:&str,uri:&str,suggested_path:&str)->Option<(String,Option<String>)>{
    let id=id_from(source).ok()?;
    if url::Url::parse(source).ok()?.scheme()!="https"{return None;}
    let package_file=Path::new(suggested_path).extension().is_some_and(|x|x.eq_ignore_ascii_case("crx"));
    let official=official_package_url(uri);
    if !package_file&&official.is_none(){return None;}
    Some((id,official.map(|u|u.to_string())))
}
pub fn download(s:&str,dir:&Path,version:Option<&str>)->Result<Manifest,String>{
    download_from_store(s,dir,version,None)
}
pub fn download_from_store(s:&str,dir:&Path,version:Option<&str>,offered:Option<&str>)->Result<Manifest,String>{
    let id=id_from(s)?;let version=engine_version(version);
    let agent:ureq::Agent=ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(35))).https_only(true).build().into();
    let mut failures=Vec::new();
    let mut routes=Vec::new();
    if let Some(u)=offered.and_then(official_package_url){routes.push(("Store package",u));}
    // Different Store listings respond to Chrome and Chromium update clients.
    for product in ["chromecrx","chromium"]{routes.push((product,download_url(&id,version,product)));}
    // Prefer the actual package offered by Add to Chrome, then try the update
    // service if its short-lived URL has expired. All routes must verify
    // the developer signature and match the listing's extension ID.
    for (route,url) in routes{
        let ua=format!("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{version} Safari/537.36");
        let mut response=match agent.get(url.as_str())
            .header("User-Agent",ua.as_str())
            .header("Accept","application/x-chrome-extension,application/octet-stream").call(){
                Ok(r)=>r,Err(e)=>{failures.push(format!("{route}: {e}"));continue;}
            };
        let status=response.status().as_u16();
        if status!=200{failures.push(format!("{route}: HTTP {status}"));continue;}
        let mut data=Vec::new();
        if let Err(e)=response.body_mut().as_reader().take((LIMIT+1) as u64).read_to_end(&mut data){failures.push(format!("{route}: {e}"));continue;}
        if data.len()>LIMIT{return Err("Download exceeds 64 MB.".into());}
        if !data.starts_with(b"Cr24"){failures.push(format!("{route}: no signed CRX returned"));continue;}
        // Even a correctly signed package for a different ID is unacceptable.
        match unpack(&data,Some(&id),&dir.join("managed-extensions")){
            Ok(m)=>return Ok(m),Err(e)=>failures.push(format!("{route}: {e}")),
        }
    }
    Err(format!("Chrome Web Store did not provide a compatible package ({}). Try Download for Velocity again, Import signed CRX or Load unpacked extension.",failures.join("; ")))
}
pub fn local(path:&Path,dir:&Path)->Result<Manifest,String>{let f=fs::File::open(path).map_err(|e|e.to_string())?;let mut data=Vec::new();f.take((LIMIT+1) as u64).read_to_end(&mut data).map_err(|e|e.to_string())?;if data.len()>LIMIT{return Err("Package exceeds 64 MB.".into())}unpack(&data,None,&dir.join("managed-extensions"))}
#[cfg(windows)]pub fn choose()->Option<PathBuf>{rfd::FileDialog::new().add_filter("Signed Chrome extension",&["crx"]).pick_file()}
#[cfg(not(windows))]pub fn choose()->Option<PathBuf>{None}
#[cfg(test)]mod tests{use super::*;#[test]fn ids(){let id="abcdefghijklmnopabcdefghijklmnop";assert_eq!(id_from(id).unwrap(),id);assert_eq!(id_from(&format!("https://chromewebstore.google.com/detail/test/{id}")).unwrap(),id);assert!(id_from(&format!("https://example.com/detail/{id}")).is_err());assert!(verify(b"bad",None).is_err());
assert_eq!(id_from(&format!("https://chrome.google.com/webstore/detail/test/{id}")).unwrap(),id);
assert_eq!(engine_version(Some("144.0.1.2")),"144.0.1.2");
assert_eq!(engine_version(Some("bad")),"143.0.7499.41");
let u=download_url(id,"144.0.1.2","chromecrx");
assert!(u.query_pairs().any(|(k,v)|k=="x"&&v==format!("id={id}&installsource=ondemand&uc")));
assert!(u.query_pairs().any(|(k,v)|k=="prodversion"&&v=="144.0.1.2"));
}}

#[cfg(test)]
mod package_tests{
    use super::*;
    use p256::{ecdsa::{SigningKey,Signature,signature::Signer},pkcs8::EncodePublicKey};
    use std::io::Write;
    #[test]
    fn signed_package_roundtrip(){
        let mut zip=zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("manifest.json",zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(br#"{"manifest_version":3,"name":"Velocity test","version":"1.0","action":{"default_popup":"popup.html"}}"#).unwrap();
        zip.start_file("popup.html",zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(b"<p>Test extension</p>").unwrap();
        let archive=zip.finish().unwrap().into_inner();
        let key=SigningKey::from_slice(&[7u8;32]).unwrap();
        let der=key.verifying_key().to_public_key_der().unwrap().as_bytes().to_vec();
        let id=key_id(&der);
        let signed=Signed{id:Sha256::digest(&der)[..16].to_vec()}.encode_to_vec();
        let mut msg=b"CRX3 SignedData\0".to_vec();msg.extend((signed.len() as u32).to_le_bytes());msg.extend(&signed);msg.extend(&archive);
        let sig:Signature=key.sign(&msg);
        let header=Header{rsa:vec![],ecdsa:vec![Proof{key:der,sig:sig.to_der().as_bytes().to_vec()}],signed}.encode_to_vec();
        let mut crx=b"Cr24".to_vec();crx.extend(3u32.to_le_bytes());crx.extend((header.len() as u32).to_le_bytes());crx.extend(header);crx.extend(archive);
        let root=std::env::temp_dir().join(format!("velocity-crx-{}",uuid::Uuid::new_v4()));
        let m=unpack(&crx,Some(&id),&root).unwrap();
        assert_eq!(m.name,"Velocity test");assert_eq!(m.popup.as_deref(),Some("popup.html"));
        assert!(unpack(&crx,Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),&root).is_err());
        *crx.last_mut().unwrap()^=1;
        assert!(verify(&crx,Some(&id)).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]mod store_click_tests{
    use super::*;
    #[test]fn only_store_extension_downloads_are_intercepted(){
        let id="abcdefghijklmnopabcdefghijklmnop";
        let listing=format!("https://chromewebstore.google.com/detail/test/{id}");
        let offer="https://clients2.googleusercontent.com/crx/blobs/123/extension.crx";
        let (actual,uri)=store_download_request(&listing,offer,r"C:\Downloads\example.crx").unwrap();
        assert_eq!(actual,id);assert_eq!(uri.as_deref(),Some(offer));
        assert_eq!(store_download_request(&listing,"blob:https://chromewebstore.google.com/123","example.crx").unwrap(),(id.into(),None));
        assert!(store_download_request(&listing,"https://example.com/test.zip","test.zip").is_none());
        assert!(store_download_request("https://evil.example/detail/test/abcdefghijklmnopabcdefghijklmnop",offer,"extension.crx").is_none());
        assert!(store_download_request("https://chromewebstore.google.com.evil.example/detail/test/abcdefghijklmnopabcdefghijklmnop",offer,"extension.crx").is_none());
        assert!(store_download_request("https://username@chromewebstore.google.com/detail/test/abcdefghijklmnopabcdefghijklmnop",offer,"extension.crx").is_none());
        assert!(store_download_request(&listing,"https://clients2.googleusercontent.com.evil.example/extension.crx","extension.crx").unwrap().1.is_none());
        assert!(store_download_request(&listing,"http://clients2.googleusercontent.com/extension.crx","extension.crx").unwrap().1.is_none());
        assert!(store_download_request(&listing,"https://clients2.googleusercontent.com:8443/extension.crx","extension.crx").unwrap().1.is_none());
    }
}
