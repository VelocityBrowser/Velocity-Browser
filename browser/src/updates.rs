//! Fixed, build-time GitHub release channel. Verified staging and user-confirmed in-place upgrades.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{io::{Read, Write}, path::Path, time::Duration};
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const ASSET: &str = "Velocity-Setup.exe";
const DIRECT_ASSET: &str = "Velocity.exe";
const MAX_BYTES: u64 = 150 * 1024 * 1024;

#[derive(Clone, Debug, Serialize)]
pub struct Release { pub version: String, pub public_version: String, pub notes: String, pub url: String, pub sha256: String, pub size: u64, pub direct: bool }
#[derive(Deserialize)]
struct ApiRelease { tag_name: String, name: Option<String>, body: Option<String>, draft: bool, prerelease: bool, assets: Vec<Asset> }
#[derive(Deserialize)]
struct Asset { name: String, state: String, size: u64, digest: Option<String>, browser_download_url: String }
fn version(s: &str) -> Option<[u32;3]> {
    let mut it=s.split('.'); let mut v=[0;3];
    for n in &mut v { let x=it.next()?; if x.is_empty() || !x.bytes().all(|b|b.is_ascii_digit()) || (x.len()>1 && x.starts_with('0')) {return None;} *n=x.parse().ok()?; }
    if it.next().is_some(){return None;} Some(v)
}
// The release title is display-only; tag, asset URL, size and hash remain authoritative.
fn public_label(name:Option<&str>,build:&str)->String {
    if let Some(label)=name.and_then(|n|n.strip_prefix("Velocity v")){
        let parts:Vec<_>=label.split('.').collect();
        if (2..=3).contains(&parts.len())&&parts.iter().all(|p|!p.is_empty()&&p.bytes().all(|b|b.is_ascii_digit())&&(p.len()==1||!p.starts_with('0'))&&p.parse::<u32>().is_ok()){return label.into();}
    }
    build.into()
}
fn valid_repo(s:&str)->bool { let p:Vec<_>=s.split('/').collect();p.len()==2 && p.iter().all(|x|!x.is_empty() && *x!="." && *x!=".." && x.bytes().all(|b|b.is_ascii_alphanumeric() || b"-_.".contains(&b))) }
pub const fn store_managed()->bool { cfg!(feature="microsoft-store") }
pub fn repo()->Option<&'static str>{if store_managed(){None}else{option_env!("VELOCITY_RELEASE_REPO").filter(|s|valid_repo(s))}}
fn select(r:ApiRelease,repo:&str,current:&str)->Result<Option<Release>,String>{
    if r.draft || r.prerelease{return Ok(None);}
    let v=r.tag_name.strip_prefix('v').ok_or("Release tag must be vMAJOR.MINOR.PATCH")?;
    if version(v).ok_or("Invalid release version")? <= version(current).ok_or("Invalid installed version")? {return Ok(None);}
    let a=r.assets.iter().find(|a|a.name==DIRECT_ASSET && a.state=="uploaded").or_else(||r.assets.iter().find(|a|a.name==ASSET && a.state=="uploaded")).ok_or("New release does not contain a Windows update")?;
    let direct=a.name==DIRECT_ASSET;
    let url=format!("https://github.com/{repo}/releases/download/{}/{}",r.tag_name,a.name);
    if a.browser_download_url!=url || a.size==0 || a.size>MAX_BYTES{return Err("Invalid release asset".into());}
    let digest=a.digest.as_deref().and_then(|s|s.strip_prefix("sha256:")).filter(|s|s.len()==64 && s.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("Update has no valid SHA-256 digest")?;
    Ok(Some(Release{version:v.into(),public_version:public_label(r.name.as_deref(),v),notes:r.body.unwrap_or_default().chars().take(16000).collect(),url,sha256:digest.to_ascii_lowercase(),size:a.size,direct}))
}
pub fn check()->Result<Option<Release>,String>{
    let repo=repo().ok_or("No release channel configured. Use the publisher's official download.")?;
    let agent:ureq::Agent=ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(20))).https_only(true).build().into();
    let api=format!("https://api.github.com/repos/{repo}/releases/latest");
    let mut response=agent.get(api.as_str()).header("User-Agent","Velocity-Browser").header("Accept","application/vnd.github+json").call().map_err(|e|format!("Update check failed: {e}"))?;
    let mut data=Vec::new();response.body_mut().as_reader().take(1024*1024+1).read_to_end(&mut data).map_err(|e|e.to_string())?;
    if data.len()>1024*1024{return Err("Release metadata too large".into());}
    select(serde_json::from_slice(&data).map_err(|e|e.to_string())?,repo,CURRENT)
}
#[cfg(windows)] pub fn choose(r:&Release)->Option<std::path::PathBuf>{rfd::FileDialog::new().set_title("Save verified Velocity update").set_file_name(if r.direct{DIRECT_ASSET.to_string()}else{format!("Velocity-{}-Setup.exe",r.version)}).add_filter("Windows executable",&["exe"]).save_file()}
#[cfg(not(windows))] pub fn choose(_: &Release)->Option<std::path::PathBuf>{None}
pub fn download(r:&Release,path:&Path)->Result<String,String>{
    if store_managed(){return Err("Microsoft Store manages application updates for this edition.".into());}
    if path.exists(){return Err("Choose a new filename; existing files are not overwritten.".into());}
    let temp=path.with_extension(format!("{}.part",uuid::Uuid::new_v4()));
    let result=(||->Result<String,String>{
        let agent:ureq::Agent=ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(300))).https_only(true).build().into();
        let mut response=agent.get(r.url.as_str()).header("User-Agent","Velocity-Browser").call().map_err(|e|e.to_string())?;
        let mut file=std::fs::OpenOptions::new().write(true).create_new(true).open(&temp).map_err(|e|e.to_string())?;
        let mut reader=response.body_mut().as_reader();let mut hash=Sha256::new();let mut total=0u64;let mut buf=[0u8;65536];
        loop{let n=reader.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break;}total+=n as u64;if total>r.size || total>MAX_BYTES{return Err("Update exceeds expected size".into());}hash.update(&buf[..n]);file.write_all(&buf[..n]).map_err(|e|e.to_string())?;}
        if total!=r.size || format!("{:x}",hash.finalize())!=r.sha256{return Err("Update checksum or size mismatch; download rejected".into());}
        file.sync_all().map_err(|e|e.to_string())?;drop(file);
        // Preserve Windows internet-origin warning / SmartScreen checks.
        #[cfg(windows)] {
            use std::ffi::OsString;
            let mut zone:OsString=temp.as_os_str().to_owned();zone.push(":Zone.Identifier");
            std::fs::write(std::path::PathBuf::from(zone),format!("[ZoneTransfer]\r\nZoneId=3\r\nHostUrl={}\r\n",r.url)).map_err(|e|format!("Could not mark internet download: {e}"))?;
        }
        // Hard link publishes without replacing an existing destination. Same directory/volume.
        std::fs::hard_link(&temp,path).map_err(|e|format!("Could not save update (choose a new filename on an NTFS drive): {e}"))?;
        Ok(format!("Verified update saved: {}",path.display()))
    })();let _=std::fs::remove_file(&temp);result
}

fn verify_file(r:&Release,path:&Path)->Result<(),String>{
    let mut file=std::fs::File::open(path).map_err(|e|e.to_string())?;
    if file.metadata().map_err(|e|e.to_string())?.len()!=r.size{return Err("Update size mismatch".into());}
    let mut hash=Sha256::new();let mut buf=[0u8;65536];let mut total=0u64;
    loop{let n=file.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break;}total+=n as u64;if total>r.size{return Err("Update size mismatch".into());}hash.update(&buf[..n]);}
    if total!=r.size || format!("{:x}",hash.finalize())!=r.sha256{return Err("Update checksum mismatch".into());}Ok(())
}
pub fn stage(r:&Release,dir:&Path)->Result<std::path::PathBuf,String>{
    if store_managed(){return Err("Microsoft Store manages application updates for this edition.".into());}
    if !signed_updates_configured(){return Err("Automatic installation requires a configured trusted publisher certificate. Use the official release page or Microsoft Store.".into());}
    if version(&r.version).is_none()||r.sha256.len()!=64||!r.sha256.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid update metadata".into());}
    let folder=dir.join("updates").join(format!("{}-{}",r.version,r.sha256));
    std::fs::create_dir_all(&folder).map_err(|e|e.to_string())?;
    let path=folder.join(if r.direct {DIRECT_ASSET}else{ASSET});
    if path.exists(){verify_file(r,&path)?;}else{download(r,&path)?;verify_file(r,&path)?;}
    Ok(path)
}
pub fn signed_updates_configured()->bool {
    !store_managed() && option_env!("VELOCITY_UPDATE_SIGNER_SHA256").is_some_and(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))
}
#[cfg(windows)]
pub fn install_after_exit(r:&Release,path:&Path,restart:bool)->Result<(),String>{
    if store_managed(){return Err("Microsoft Store manages application updates for this edition.".into());}
    if !signed_updates_configured(){return Err("Automatic installation requires a configured trusted publisher certificate. Use the official release page or Microsoft Store.".into());}
    use std::os::windows::process::CommandExt;
    if !restart && !r.direct {return Err("Legacy installer updates require manual approval.".into());}
    verify_file(r,path)?;
    let exe=std::env::current_exe().map_err(|e|e.to_string())?;
    if r.direct && exe.file_name().and_then(|n|n.to_str()).is_none_or(|n|!n.eq_ignore_ascii_case(DIRECT_ASSET)){return Err("Direct updates require the filename Velocity.exe. Close the browser, rename the executable to Velocity.exe and reopen it.".into());}
    let ps=std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or("Missing Windows system directory")?).join("System32").join("WindowsPowerShell").join("v1.0").join("powershell.exe");
    let script=r#"
$ErrorActionPreference='Stop'
$path=$env:VELOCITY_INSTALLER
$browser=$env:VELOCITY_BROWSER_EXE
$restart=$env:VELOCITY_RESTART -eq '1'
$exited=$false
$replaced=$false
$next=$null
$backup=$null
try {
  $parent=Get-Process -Id ([int]$env:VELOCITY_PARENT_PID) -ErrorAction SilentlyContinue
  if ($parent -and !$parent.WaitForExit(60000)) { throw 'Velocity is still running. Close it and try again.' }
  $exited=$true
  if ((Get-Item -LiteralPath $path).Length -ne [long]$env:VELOCITY_EXPECTED_SIZE -or
      (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $env:VELOCITY_EXPECTED_SHA) { throw 'Installer integrity check failed.' }
  $pin=$env:VELOCITY_SIGNER_PIN
  if (!$pin -or $pin -notmatch '^[0-9a-fA-F]{64}$') { throw 'A trusted publisher certificate is required.' }
  & {
    $sig=Get-AuthenticodeSignature -LiteralPath $path
    if ($sig.Status -ne 'Valid' -or !$sig.SignerCertificate) { throw 'The update is not signed by a trusted publisher.' }
    $sha=[Security.Cryptography.SHA256]::Create()
    try { $fingerprint=[BitConverter]::ToString($sha.ComputeHash($sig.SignerCertificate.RawData)).Replace('-','') } finally { $sha.Dispose() }
    if ($fingerprint -ne $pin) { throw 'Update publisher certificate does not match.' }
  }
  if ($env:VELOCITY_DIRECT -eq '1') {
    # Use a same-volume replacement with a rollback copy; never touch profile files.
    $suffix=[Guid]::NewGuid().ToString('N')
    $next="$browser.$suffix.pending"
    $backup="$browser.$suffix.previous"
    [IO.File]::Copy($path,$next,$false)
    if ((Get-Item -LiteralPath $next).Length -ne [long]$env:VELOCITY_EXPECTED_SIZE -or
        (Get-FileHash -LiteralPath $next -Algorithm SHA256).Hash -ne $env:VELOCITY_EXPECTED_SHA) { throw 'Staged executable failed integrity check.' }
    # Ensure Windows retains the internet origin and applies its normal security policy.
    Set-Content -LiteralPath $next -Stream Zone.Identifier -Value ("[ZoneTransfer]`r`nZoneId=3") -ErrorAction Stop
    [IO.File]::Replace($next,$browser,$backup)
    $replaced=$true
    Set-Content -LiteralPath $browser -Stream Zone.Identifier -Value ("[ZoneTransfer]`r`nZoneId=3") -ErrorAction Stop
    if ($restart) {
      $p=Start-Process -FilePath $browser -PassThru -ErrorAction Stop
      if ($p.WaitForExit(5000) -and $p.ExitCode -ne 0) { throw 'Updated browser exited with an error.' }
      Remove-Item -LiteralPath $backup -ErrorAction SilentlyContinue
    } else {
      # No app launch or setup UI when the user closes normally.
      # Preserve the immediate previous executable; remove older recovery copies.
      $dir=Split-Path -Parent $browser
      $name=[IO.Path]::GetFileName($browser)
      Get-ChildItem -LiteralPath $dir -File -ErrorAction SilentlyContinue | Where-Object { $_.Name -match ('^' + [regex]::Escape($name) + '[.][a-f0-9]{32}[.]previous$') -and $_.FullName -ne $backup } | Remove-Item -ErrorAction SilentlyContinue
    }
    $replaced=$false
  } else {
    $p=Start-Process -FilePath $path -ArgumentList '/SILENT','/NORESTART','/SP-' -Wait -PassThru
    if ($p.ExitCode -ne 0) { throw ('Installer returned exit code '+$p.ExitCode) }
    Start-Process -FilePath $browser
  }
  Remove-Item -LiteralPath $path -ErrorAction SilentlyContinue
} catch {
  $message=$_.Exception.Message
  if ($replaced -and $backup -and (Test-Path -LiteralPath $backup)) {
    try { $failed="$browser.$suffix.failed"; [IO.File]::Replace($backup,$browser,$failed); $replaced=$false; Remove-Item -LiteralPath $failed -ErrorAction SilentlyContinue } catch { $message += " Rollback failed; previous executable: $backup" }
  }
  if ($restart) {
    try { Add-Type -AssemblyName System.Windows.Forms; [void][Windows.Forms.MessageBox]::Show($message,'Velocity update') } catch {}
    if ($exited -and !$replaced) { try { Start-Process -FilePath $browser } catch {} }
  } else {
    try { Add-Content -LiteralPath (Join-Path (Split-Path -Parent $path) 'update-error.log') -Value $message } catch {}
  }
} finally {
  if ($next) { Remove-Item -LiteralPath $next -ErrorAction SilentlyContinue }
}
"#;
    let pin=if signed_updates_configured(){option_env!("VELOCITY_UPDATE_SIGNER_SHA256").unwrap_or("")}else{""};
    std::process::Command::new(ps).args(["-NoProfile","-NonInteractive","-Command",script])
        .env("VELOCITY_INSTALLER",path).env("VELOCITY_BROWSER_EXE",exe)
        .env("VELOCITY_PARENT_PID",std::process::id().to_string())
        .env("VELOCITY_EXPECTED_SHA",&r.sha256).env("VELOCITY_EXPECTED_SIZE",r.size.to_string())
        .env("VELOCITY_SIGNER_PIN",pin).env("VELOCITY_DIRECT",if r.direct{"1"}else{"0"}).env("VELOCITY_RESTART",if restart{"1"}else{"0"}).creation_flags(0x08000000).spawn().map_err(|e|e.to_string())?;
    Ok(())
}
#[cfg(not(windows))]
pub fn install_after_exit(_: &Release,_:&Path,_:bool)->Result<(),String>{Err("In-place installation requires Windows.".into())}
#[cfg(test)] mod tests {use super::*;
#[test]fn unsigned_build_rejects_in_app_installation() {
    if signed_updates_configured() || store_managed() { return; }
    let r=select(sample(),"owner/velocity","0.2.11").unwrap().unwrap();
    let dir=std::env::temp_dir().join(format!("velocity-unsigned-test-{}",uuid::Uuid::new_v4()));
    assert!(stage(&r,&dir).unwrap_err().contains("trusted publisher certificate"));
    #[cfg(windows)] assert!(install_after_exit(&r,&dir.join(DIRECT_ASSET),true).unwrap_err().contains("trusted publisher certificate"));
    assert!(!dir.exists());
}
#[test]fn versions(){assert!(version("0.2.11")>version("0.2.9"));assert!(version("0.3.0")>version("0.2.99"));assert_eq!(version("0.2.11-beta"),None);assert_eq!(version("0.02.11"),None);assert!(!valid_repo("../x"));assert!(valid_repo("owner/velocity"));}
#[test]fn verifies_cached_installer(){let path=std::env::temp_dir().join(format!("velocity-test-{}",uuid::Uuid::new_v4()));let bytes=b"test installer";std::fs::write(&path,bytes).unwrap();let mut r=select(sample(),"owner/velocity","0.2.11").unwrap().unwrap();r.size=bytes.len() as u64;r.sha256=format!("{:x}",Sha256::digest(bytes));assert!(verify_file(&r,&path).is_ok());std::fs::write(&path,b"bad").unwrap();assert!(verify_file(&r,&path).is_err());let _=std::fs::remove_file(path);}
fn sample()->ApiRelease{ApiRelease{tag_name:"v0.2.12".into(),name:None,body:Some("New features".into()),draft:false,prerelease:false,assets:vec![Asset{name:ASSET.into(),state:"uploaded".into(),size:100,digest:Some(format!("sha256:{}","a".repeat(64))),browser_download_url:"https://github.com/owner/velocity/releases/download/v0.2.12/Velocity-Setup.exe".into()}]}}
#[test]fn standalone_release_only(){let mut x=sample();x.assets=vec![Asset{name:DIRECT_ASSET.into(),state:"uploaded".into(),size:101,digest:Some(format!("sha256:{}","b".repeat(64))),browser_download_url:"https://github.com/owner/velocity/releases/download/v0.2.12/Velocity.exe".into()}];let r=select(x,"owner/velocity","0.2.11").unwrap().unwrap();assert!(r.direct);assert_eq!(r.size,101);}
#[test]fn direct_asset_preferred(){let mut x=sample();x.assets.push(Asset{name:DIRECT_ASSET.into(),state:"uploaded".into(),size:101,digest:Some(format!("sha256:{}","b".repeat(64))),browser_download_url:"https://github.com/owner/velocity/releases/download/v0.2.12/Velocity.exe".into()});let r=select(x,"owner/velocity","0.2.11").unwrap().unwrap();assert!(r.direct);assert_eq!(r.size,101);assert!(!select(sample(),"owner/velocity","0.2.11").unwrap().unwrap().direct);}
#[test]fn release_rules(){assert!(select(sample(),"owner/velocity","0.2.11").unwrap().is_some());assert!(select(sample(),"owner/velocity","0.2.12").unwrap().is_none());assert!(select(sample(),"owner/velocity","0.3.0").unwrap().is_none());let mut x=sample();x.prerelease=true;assert!(select(x,"owner/velocity","0.2.11").unwrap().is_none());let mut x=sample();x.assets[0].digest=None;assert!(select(x,"owner/velocity","0.2.11").is_err());assert!(select(sample(),"other/velocity","0.2.11").is_err());}
}

#[cfg(test)]
mod public_version_tests {
    use super::*;
    #[test] fn display_label_does_not_change_update_order(){
        assert_eq!(public_label(Some("Velocity v0.1"),"0.2.27"),"0.1");
        assert_eq!(public_label(Some("Velocity v0.1.1"),"0.2.28"),"0.1.1");
        assert_eq!(public_label(Some("Velocity v0.01"),"0.2.27"),"0.2.27");
        assert_eq!(public_label(None,"0.2.26"),"0.2.26");
        assert!(version("0.2.27")>version("0.2.26"));
        let release=|| ApiRelease{
            tag_name:"v0.2.27".into(),name:Some("Velocity v0.1".into()),body:None,draft:false,prerelease:false,
            assets:vec![Asset{name:DIRECT_ASSET.into(),state:"uploaded".into(),size:100,digest:Some(format!("sha256:{}","a".repeat(64))),browser_download_url:"https://github.com/owner/velocity/releases/download/v0.2.27/Velocity.exe".into()}]
        };
        let update=select(release(),"owner/velocity","0.2.26").unwrap().unwrap();
        assert_eq!(update.version,"0.2.27");
        assert_eq!(update.public_version,"0.1");
        assert!(update.direct);
        assert!(select(release(),"owner/velocity","0.2.27").unwrap().is_none());
        assert!(select(release(),"owner/velocity","0.2.28").unwrap().is_none());
    }
}

#[cfg(all(test,feature="microsoft-store",windows))]
mod store_tests {
    use super::*;
    #[test] fn store_blocks_standalone_updates() {
        let release=Release{version:"1.0.1".into(),public_version:"1.0.1".into(),notes:String::new(),url:"https://example.invalid/Velocity.exe".into(),sha256:"a".repeat(64),size:123,direct:true};
        let dir=std::env::temp_dir().join(format!("velocity-store-test-{}",uuid::Uuid::new_v4()));
        assert!(store_managed()); assert!(repo().is_none()); assert!(check().is_err());
        assert!(!signed_updates_configured());
        assert!(stage(&release,&dir).is_err());
        assert!(download(&release,&dir.join("Velocity.exe")).is_err());
        assert!(install_after_exit(&release,&dir.join("Velocity.exe"),true).is_err());
        assert!(!dir.exists());
    }
}
