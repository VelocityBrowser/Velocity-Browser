//! Explicit, local-only migration. Never reads another browser's password DB,
//! cookies, encryption keys or session tokens. CSV passwords never enter the UI.
use crate::{Disk,Entry,passwords};
use std::{collections::HashSet,fs,path::{Path,PathBuf},io::Read};
const MAX_FILE:u64=64*1024*1024;
// The selected export is bounded by file size, not an arbitrary row count.
fn safe_url(raw:&str)->Option<String>{
    if raw.len()>4096{return None;}
    let u=url::Url::parse(raw).ok()?;
    if !matches!(u.scheme(),"https"|"http")||u.host_str().is_none()||!u.username().is_empty()||u.password().is_some(){return None;}
    Some(u.to_string())
}
fn bounded_read(path:&Path)->Result<Vec<u8>,String>{
    let f=fs::File::open(path).map_err(|_|"Cannot open selected file. Close the source browser and retry.")?;
    if f.metadata().map_err(|_|"Cannot inspect selected file.")?.len()>MAX_FILE{return Err("Selected file exceeds 64 MB.".into());}
    let mut data=Vec::new();f.take(MAX_FILE+1).read_to_end(&mut data).map_err(|_|"Cannot read selected file.")?;
    if data.len() as u64>MAX_FILE{return Err("Selected file exceeds 64 MB.".into());}Ok(data)
}
fn parse_bookmarks(data:&[u8])->Result<Vec<Entry>,String>{
    let value:serde_json::Value=serde_json::from_slice(data).map_err(|_|"Invalid Chromium Bookmarks file.")?;
    let roots=value.get("roots").and_then(|v|v.as_object()).ok_or("Missing Chromium bookmark roots.")?;
    let mut stack:Vec<_>=roots.values().collect();let mut result=Vec::new();let mut seen=HashSet::new();
    while let Some(node)=stack.pop(){
        if let Some(url)=node.get("url").and_then(|v|v.as_str()).and_then(safe_url){if seen.insert(url.clone()){let title=node.get("name").and_then(|v|v.as_str()).unwrap_or(&url).chars().take(300).collect();result.push(Entry{url,title});}}
        if let Some(children)=node.get("children").and_then(|v|v.as_array()){stack.extend(children.iter().rev());}
    }Ok(result)
}
fn read_history(path:&Path)->Result<Vec<Entry>,String>{
    let db=rusqlite::Connection::open_with_flags(path,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e|format!("Cannot open History: {e}. Close the source browser first."))?;
    let mut stmt=db.prepare("SELECT url, title FROM urls ORDER BY last_visit_time DESC").map_err(|e|format!("Cannot read History schema: {e}"))?;
    let rows=stmt.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,Option<String>>(1)?))).map_err(|_|"Cannot read History database.")?;
    let mut seen=HashSet::new();let mut result=Vec::new();for row in rows{let (raw,title)=row.map_err(|e|format!("Invalid History row: {e}"))?;if let Some(url)=safe_url(&raw){if seen.insert(url.clone()){let title=title.as_deref().filter(|s|!s.is_empty()).unwrap_or(&url).chars().take(300).collect();result.push(Entry{url,title});}}}Ok(result)
}
fn merge(target:&mut Vec<Entry>,items:Vec<Entry>)->usize{
    let mut seen:HashSet<String>=target.iter().map(|e|e.url.clone()).collect();let mut added=0;for item in items{if seen.insert(item.url.clone()){target.push(item);added+=1;}}added
}
#[derive(Clone,Debug,serde::Serialize)]
pub struct SourceProfile { pub id:String, pub label:String, pub browser:String, pub bookmarks:bool, pub history:bool, #[serde(skip)] path:PathBuf }
#[cfg(windows)]
fn profile_roots()->Vec<(&'static str,&'static str,PathBuf)>{
    let mut roots=Vec::new();
    if let Some(p)=std::env::var_os("LOCALAPPDATA").map(PathBuf::from){
        roots.extend([("chrome","Google Chrome",p.join("Google/Chrome/User Data")),("edge","Microsoft Edge",p.join("Microsoft/Edge/User Data")),("brave","Brave",p.join("BraveSoftware/Brave-Browser/User Data")),("vivaldi","Vivaldi",p.join("Vivaldi/User Data"))]);
    }
    for base in ["APPDATA","LOCALAPPDATA"] {
        if let Some(p)=std::env::var_os(base).map(PathBuf::from){
            for (id,label,folder) in [("opera","Opera","Opera Stable"),("operagx","Opera GX","Opera GX Stable"),("operagx","Opera GX","Opera GX"),("operagx","Opera GX","Opera GX Stable_side_profiles")]{
                for vendor in ["Opera Software","OperaSoftware"]{
                    roots.push((id,label,p.join(vendor).join(folder)));
                }
            }
        }
    }
    roots
}
fn profile_candidates(root:&Path,opera:bool)->Vec<PathBuf>{
    let mut candidates=vec![root.to_path_buf(),root.join("Default")];
    if let Ok(rows)=fs::read_dir(root){
        candidates.extend(rows.filter_map(Result::ok).filter(|e|e.file_type().is_ok_and(|t|t.is_dir())).filter(|e|{let n=e.file_name();let n=n.to_string_lossy();n.starts_with("Profile ")}).map(|e|e.path()).take(100));
    }
    if opera{
        let mut side_roots=vec![root.join("_side_profiles")];
        if root.file_name().is_some_and(|n|n.to_string_lossy().ends_with("_side_profiles")){side_roots.push(root.to_path_buf());}
        for side in side_roots{
            if let Ok(rows)=fs::read_dir(side){
                for e in rows.filter_map(Result::ok).filter(|e|e.file_type().is_ok_and(|t|t.is_dir())).take(100){
                    let dir=e.path();candidates.push(dir.join("Default"));candidates.push(dir);
                }
            }
        }
    }
    candidates.sort();candidates.dedup();candidates
}
fn has_data(dir:&Path)->bool{dir.join("Bookmarks").is_file()||dir.join("History").is_file()}
// Prefer the browser's actual existing data root; never use a missing first candidate.
fn picker_root(roots:impl IntoIterator<Item=PathBuf>,opera:bool)->Option<PathBuf>{
    let existing:Vec<_>=roots.into_iter().filter(|root|root.is_dir()).collect();
    existing.iter().find(|root|profile_candidates(root,opera).iter().any(|dir|has_data(dir)))
        .cloned().or_else(||existing.into_iter().next())
}
#[cfg(windows)]
fn browser_picker_root(browser:&str)->Option<PathBuf>{
    picker_root(profile_roots().into_iter().filter(|(id,_,_)|*id==browser).map(|(_,_,path)|path),matches!(browser,"opera"|"operagx"))
}
fn profile_help(browser:&str)->&'static str{
    match browser{
        "opera"|"operagx"=>"opera://about",
        "chrome"=>"chrome://version",
        "edge"=>"edge://version",
        "brave"=>"brave://version",
        "vivaldi"=>"vivaldi://about",
        _=>"your browser's About or Version page",
    }
}
#[cfg(windows)]
pub fn detect_profiles()->Vec<SourceProfile>{
    let mut found=Vec::new();let mut seen=HashSet::new();
    for (browser,label,root) in profile_roots(){
        for dir in profile_candidates(&root,browser=="opera"||browser=="operagx"){
            if !has_data(&dir){continue;}
            let canonical=fs::canonicalize(&dir).unwrap_or_else(|_|dir.clone());
            if !seen.insert(canonical){continue;}
            let bookmarks=dir.join("Bookmarks").is_file();let history=dir.join("History").is_file();
            let suffix=if dir==root{"Main profile".to_string()}else{dir.strip_prefix(&root).unwrap_or(&dir).to_string_lossy().into_owned()};
            // Stable opaque identifier; profile paths stay native.
            use sha2::{Digest,Sha256};
            let id=format!("{browser}/{:x}",Sha256::digest(dir.to_string_lossy().as_bytes()));
            found.push(SourceProfile{id,label:format!("{label} — {suffix}"),browser:browser.into(),bookmarks,history,path:dir});
        }
    }found
}
#[cfg(not(windows))]
pub fn detect_profiles()->Vec<SourceProfile>{Vec::new()}
#[cfg(windows)]
fn import_directory(disk:&mut Disk,dir:&Path,bookmarks:bool,history:bool)->String{
    if !bookmarks&&!history{return "Select at least one data type.".into();}
    let mut results=Vec::new();
    if bookmarks{results.push(match bounded_read(&dir.join("Bookmarks")).and_then(|b|parse_bookmarks(&b)){Ok(rows)=>format!("{} bookmarks imported",merge(&mut disk.bookmarks,rows)),Err(e)=>format!("Bookmarks: {e}")});}
    if history{results.push(match read_history(&dir.join("History")){Ok(rows)=>format!("{} history entries imported",merge(&mut disk.history,rows)),Err(e)=>format!("History: {e}")});}
    format!("{}. Existing entries kept; duplicate URLs skipped.",results.join(" · "))
}
#[cfg(windows)]
pub fn import_detected(disk:&mut Disk,profiles:&[SourceProfile],id:&str,bookmarks:bool,history:bool)->String{
    let Some(profile)=profiles.iter().find(|p|p.id==id) else{return "Choose a detected browser or browse for its profile folder.".into();};
    import_directory(disk,&profile.path,bookmarks,history)
}
#[cfg(not(windows))]
pub fn import_detected(_: &mut Disk,_:&[SourceProfile],_:&str,_:bool,_:bool)->String{"Browser import requires Windows.".into()}
#[cfg(windows)]
pub fn import_profile(disk:&mut Disk,browser:&str,bookmarks:bool,history:bool)->String{
    if !bookmarks&&!history{return "Select at least one data type.".into();}
    let label=match browser{"operagx"=>"Opera GX","opera"=>"Opera","chrome"=>"Google Chrome","edge"=>"Microsoft Edge","brave"=>"Brave","vivaldi"=>"Vivaldi",_=>"Chromium"};
    let mut dialog=rfd::FileDialog::new().set_title(format!("Select {label} profile folder"));
    if let Some(root)=browser_picker_root(browser){dialog=dialog.set_directory(root);}
    else if browser!="other"{
        // If the browser is not installed in a known location, start in the relevant AppData directory.
        let base=if matches!(browser,"opera"|"operagx"){"APPDATA"}else{"LOCALAPPDATA"};
        if let Some(dir)=std::env::var_os(base).map(PathBuf::from).filter(|p|p.is_dir()){dialog=dialog.set_directory(dir);}
    }
    let Some(dir)=dialog.pick_folder() else{return "Import cancelled.".into();};
    if has_data(&dir){return import_directory(disk,&dir,bookmarks,history);}
    let mut candidates=profile_candidates(&dir,matches!(browser,"opera"|"operagx"|"other")).into_iter().filter(|p|has_data(p));
    if let Some(profile)=candidates.next(){
        if candidates.next().is_none(){return import_directory(disk,&profile,bookmarks,history);}
        return format!("Several profiles found in this folder. Open {} in your source browser and choose the exact Profile Path shown there.",profile_help(browser));
    }
    format!("No Bookmarks or History file found. Open {} in your source browser, copy the exact Profile Path, close that browser, then select that folder.",profile_help(browser))
}
#[cfg(not(windows))]pub fn import_profile(_: &mut Disk,_:&str,_:bool,_:bool)->String{"Browser import requires Windows.".into()}
fn password_origin(raw:&str)->Option<String>{let u=url::Url::parse(raw).ok()?;if u.scheme()!="https"||u.host_str().is_none()||!u.username().is_empty()||u.password().is_some(){return None;}Some(u.origin().ascii_serialization())}
fn import_csv(disk:&mut Disk,data:&[u8],mut save:impl FnMut(&str,&str)->Result<(),String>)->Result<String,String>{
    let data=data.strip_prefix(&[0xef,0xbb,0xbf]).unwrap_or(data);
    // Standard Chromium CSV is comma-delimited; also accept semicolon-separated exports.
    let first=data.split(|b|*b==b'\n').next().unwrap_or_default();
    let delimiter=if first.contains(&b';')&&!first.contains(&b','){b';'}else{b','};
    let mut reader=csv::ReaderBuilder::new().delimiter(delimiter).flexible(true).from_reader(data);
    let headers=reader.headers().map_err(|_|"Invalid CSV header.")?.clone();
    let col=|name:&str|headers.iter().position(|s|s.trim().eq_ignore_ascii_case(name));
    let (Some(u),Some(n),Some(p))=(col("url"),col("username"),col("password"))else{return Err("CSV must include url, username and password columns.".into());};
    let (mut added,mut skipped,mut failed)=(0,0,0);let mut duplicates=0;let mut invalid=0;let mut seen:HashSet<_>=disk.logins.iter().map(|l|(l.site.clone(),l.username.clone())).collect();
    for row in reader.records(){let Ok(row)=row else{skipped+=1;continue;};let (Some(raw),Some(user),Some(secret))=(row.get(u),row.get(n),row.get(p))else{skipped+=1;continue;};let Some(site)=password_origin(raw)else{skipped+=1;continue;};if secret.is_empty()||secret.len()>1000||user.len()>300{skipped+=1;invalid+=1;continue;}if seen.contains(&(site.clone(),user.to_owned())){skipped+=1;duplicates+=1;continue;}
        let id=uuid::Uuid::new_v4().to_string();if save(&id,secret).is_err(){failed+=1;continue;}seen.insert((site.clone(),user.to_owned()));disk.logins.push(passwords::Login{id,site,username:user.to_owned()});added+=1;
    }Ok(format!("{added} passwords imported, {skipped} skipped, {failed} failed. {duplicates} existing login(s), {invalid} invalid length(s). Other skipped rows may have unsupported URLs or invalid CSV. Keep the export private and delete it when finished."))
}
#[cfg(windows)]pub fn import_passwords(disk:&mut Disk)->String{let Some(path)=rfd::FileDialog::new().set_title("Choose your exported password CSV").add_filter("CSV",&["csv"]).pick_file()else{return "Import cancelled.".into();};match bounded_read(&path).and_then(|b|import_csv(disk,&b,passwords::save)){Ok(s)|Err(s)=>s}}
#[cfg(not(windows))]pub fn import_passwords(_: &mut Disk)->String{"Password import requires Windows.".into()}
#[cfg(test)]mod tests{use super::*;
#[test]fn bookmarks(){let rows=parse_bookmarks(br#"{"roots":{"bar":{"children":[{"name":"A","url":"https://example.com"},{"name":"Duplicate","url":"https://example.com"},{"name":"Bad","url":"javascript:alert(1)"}]}}}"#).unwrap();assert_eq!(rows.len(),1);let mut existing=vec![];assert_eq!(merge(&mut existing,rows),1);assert_eq!(merge(&mut existing,vec![Entry{url:"https://example.com/".into(),title:"A".into()}]),0);}
#[test]fn csv_uses_vault_only(){let mut disk=Disk::default();let mut saved=Vec::new();let status=import_csv(&mut disk,b"name,url,username,password\nExample,https://example.com/login,test,\"fake,secret\"\nDuplicate,https://example.com,test,another\nBad,http://example.org,x,y\n",|_,secret|{saved.push(secret.to_owned());Ok(())}).unwrap();assert!(status.starts_with("1 passwords imported, 2 skipped"));assert_eq!(saved,vec!["fake,secret"]);assert_eq!(disk.logins[0].site,"https://example.com");assert!(!serde_json::to_string(&disk).unwrap().contains("fake,secret"));}
#[test]fn history_read_only(){let path=std::env::temp_dir().join(format!("velocity-import-test-{}.sqlite",uuid::Uuid::new_v4()));{let db=rusqlite::Connection::open(&path).unwrap();db.execute_batch("CREATE TABLE urls (url TEXT,title TEXT,last_visit_time INTEGER); INSERT INTO urls VALUES ('https://example.com','Example',1),('https://new.example','New',2),('file:///secret','bad',3);").unwrap();}let rows=read_history(&path).unwrap();assert_eq!(rows.len(),2);assert_eq!(rows[0].title,"New");fs::remove_file(path).unwrap();}
}

pub fn tab_urls(text:&str)->Vec<String>{
    let mut seen=HashSet::new();
    text.lines().filter_map(|line|safe_url(line.trim())).filter(|url|seen.insert(url.clone())).collect()
}
#[cfg(windows)]
pub fn import_tabs()->Result<Vec<String>,String>{
    let path=rfd::FileDialog::new().set_title("Choose a text file of website URLs (one per line)").add_filter("Text",&["txt"]).pick_file().ok_or("Import cancelled.")?;
    let bytes=bounded_read(&path)?;
    let text=std::str::from_utf8(&bytes).map_err(|_|"Choose a UTF-8 text file.")?;
    Ok(tab_urls(text.trim_start_matches('\u{feff}')))
}
#[cfg(not(windows))]
pub fn import_tabs()->Result<Vec<String>,String>{Err("Browser import requires Windows.".into())}
#[cfg(test)]
mod migration_limits_tests{
    use super::*;
    #[test] fn history_beyond_old_limit(){
        let path=std::env::temp_dir().join(format!("velocity-history-{}.sqlite",uuid::Uuid::new_v4()));
        {let db=rusqlite::Connection::open(&path).unwrap();
        db.execute_batch("CREATE TABLE urls (url TEXT,title TEXT,last_visit_time INTEGER); WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<6001) INSERT INTO urls SELECT 'https://example.com/'||i, 'Test', i FROM n;").unwrap();}
        assert_eq!(read_history(&path).unwrap().len(),6001);
        fs::remove_file(path).unwrap();
    }
    #[test] fn url_list(){assert_eq!(tab_urls("https://example.com\nhttps://example.com/\nfile:///secret\nhttps://another.example/").len(),2);}
}

#[cfg(test)]
mod profile_layout_tests{
    use super::*;
    #[test]fn finds_nested_opera_profiles(){
        let root=std::env::temp_dir().join(format!("velocity-layout-{}",uuid::Uuid::new_v4()));
        let side=root.join("_side_profiles").join("12345").join("Default");
        fs::create_dir_all(&side).unwrap();fs::write(side.join("Bookmarks"),"{}").unwrap();
        assert!(profile_candidates(&root,true).contains(&side));assert!(has_data(&side));
        fs::remove_dir_all(root).unwrap();
    }
    #[test]fn picker_uses_existing_browser_root(){
        let root=std::env::temp_dir().join(format!("velocity-picker-{}",uuid::Uuid::new_v4()));
        let missing=root.join("missing");
        let empty=root.join("empty");
        let actual=root.join("Opera GX Stable");
        fs::create_dir_all(&empty).unwrap();
        fs::create_dir_all(actual.join("Default")).unwrap();
        fs::write(actual.join("Default").join("Bookmarks"),"{}").unwrap();
        assert_eq!(picker_root(vec![missing.clone(),empty.clone(),actual.clone()],true),Some(actual));
        assert_eq!(picker_root(vec![missing.clone(),empty.clone()],false),Some(empty));
        assert_eq!(picker_root(vec![missing],false),None);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]fn semicolon_csv(){
        let mut disk=Disk::default();
        let status=import_csv(&mut disk,b"url;username;password\nhttps://example.com;demo;test",|_,_|Ok(())).unwrap();
        assert!(status.starts_with("1 passwords imported"));assert_eq!(disk.logins.len(),1);
    }
}
