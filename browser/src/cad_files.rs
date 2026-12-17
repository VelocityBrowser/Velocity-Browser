// Native file operations for the trusted, internal CAD page. Website IPC has
// no route here; the user chooses every destination in the native dialog.
use serde::Deserialize;
use serde_json::{json,Value};
use std::{fs::{self,File,OpenOptions},io::{Read,Write},path::Path};
use base64::{engine::general_purpose::STANDARD,Engine};

const MAX_PROJECT:usize=128*1024;
const MAX_TRIANGLES:usize=120_000;
const MAX_STL:usize=84+50*MAX_TRIANGLES;
const MAX_STL_B64:usize=((MAX_STL+2)/3)*4;
const MAX_MESSAGE:usize=MAX_STL_B64+4096;
#[derive(Debug,Clone,Copy,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Kind { Project, Stl }
impl Kind {
    fn extension(self)->&'static str{match self{Self::Project=>"vcad",Self::Stl=>"stl"}}
    fn filter(self)->&'static str{match self{Self::Project=>"Velocity CAD project",Self::Stl=>"STL mesh (millimetres)"}}
    fn title(self)->&'static str{match self{Self::Project=>"Save Velocity CAD project",Self::Stl=>"Export STL mesh"}}
}
#[derive(Debug,Deserialize)]
#[serde(tag="cmd",rename_all="snake_case",deny_unknown_fields)]
pub enum Request {
    CadWrite{request:u64,kind:Kind,name:String,payload:String},
    CadOpen{request:u64},
}
impl Request {
    pub fn id(&self)->u64{match self{Self::CadWrite{request,..}|Self::CadOpen{request}=>*request}}
}
// Do not widen the normal browser-command message limit. Only the exact
// dedicated CAD message envelope may carry a bounded mesh payload.
pub fn parse_request(body:&str)->Option<Request>{
    if body.len()>MAX_MESSAGE{return None;}
    if !(body.starts_with(r#"{"cmd":"cad_write","#)||body.starts_with(r#"{"cmd":"cad_open","#)){return None;}
    serde_json::from_str(body).ok()
}
fn project_json(bytes:&[u8])->Result<Value,String>{
    if bytes.len()>MAX_PROJECT{return Err("Project exceeds 128 KB.".into());}
    let v:Value=serde_json::from_slice(bytes).map_err(|_|"Invalid Velocity CAD project JSON.")?;
    let name=v.get("name").and_then(Value::as_str).unwrap_or("");
    if v.get("format").and_then(Value::as_str)!=Some("velocity-cad-1")
        ||name.trim().is_empty()||name.encode_utf16().count()>64
        ||name.chars().any(|c|c<='\u{001f}')
        ||!v.get("features").and_then(Value::as_array).is_some_and(|a|a.len()<=32){
        return Err("Choose a valid Velocity CAD project.".into());
    }
    Ok(v)
}
fn decode_write(kind:Kind,payload:&str)->Result<Vec<u8>,String>{
    match kind{
        Kind::Project=>{project_json(payload.as_bytes())?;Ok(payload.as_bytes().to_vec())}
        Kind::Stl=>{
            if payload.len()>MAX_STL_B64{return Err("STL mesh exceeds the export size limit.".into());}
            let bytes=STANDARD.decode(payload).map_err(|_|"Invalid STL data.")?;
            if bytes.len()<84||bytes.len()>MAX_STL||!bytes.starts_with(b"Velocity CAD | millimetres"){return Err("Invalid STL mesh header.".into());}
            let count=u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
            if count==0||count>MAX_TRIANGLES||bytes.len()!=84+count*50{return Err("Invalid or empty STL mesh.".into());}
            for triangle in bytes[84..].chunks_exact(50){
                if triangle[..48].chunks_exact(4).any(|v|!f32::from_le_bytes(v.try_into().unwrap()).is_finite()){
                    return Err("STL mesh contains a non-finite coordinate.".into());
                }
            }
            Ok(bytes)
        }
    }
}
fn filename(name:&str,kind:Kind)->String{
    let mut stem:String=name.chars().take(60).map(|c|if c.is_ascii_alphanumeric()||c==' '||c=='_'||c=='-'{c}else{'_'}).collect();
    stem=stem.trim().to_owned();
    if stem.is_empty(){stem="Velocity".into();}
    let upper=stem.to_ascii_uppercase();
    if matches!(upper.as_str(),"CON"|"PRN"|"AUX"|"NUL"|"COM1"|"COM2"|"COM3"|"COM4"|"COM5"|"COM6"|"COM7"|"COM8"|"COM9"|"LPT1"|"LPT2"|"LPT3"|"LPT4"|"LPT5"|"LPT6"|"LPT7"|"LPT8"|"LPT9"){stem=format!("Velocity_{stem}");}
    format!("{}.{}",stem,kind.extension())
}
fn extension_matches(path:&Path,ext:&str)->bool{path.extension().is_some_and(|s|s.eq_ignore_ascii_case(ext))}
fn write_atomic(path:&Path,bytes:&[u8])->Result<(),String>{
    if !path.is_absolute(){return Err("Choose an absolute file location.".into());}
    let parent=path.parent().ok_or("Choose a folder.")?;
    let temp=parent.join(format!(".velocity-cad-{}.tmp",uuid::Uuid::new_v4()));
    let result=(||->std::io::Result<()>{
        let mut file=OpenOptions::new().create_new(true).write(true).open(&temp)?;
        file.write_all(bytes)?;file.sync_all()?;drop(file);
        // The save dialog confirms replacements. A failed write/rename leaves
        // the original project untouched; the temporary file is removed.
        fs::rename(&temp,path)?;
        Ok(())
    })();
    if let Err(e)=result{let _=fs::remove_file(&temp);return Err(format!("Could not save file: {e}"));}
    Ok(())
}
fn read_project(path:&Path)->Result<Value,String>{
    if !extension_matches(path,"vcad")&&!extension_matches(path,"json"){return Err("Choose a .vcad or .json project.".into());}
    let file=File::open(path).map_err(|e|format!("Could not open project: {e}"))?;
    if !file.metadata().map_err(|e|e.to_string())?.is_file(){return Err("Choose a project file.".into());}
    let mut bytes=Vec::new();
    file.take((MAX_PROJECT+1) as u64).read_to_end(&mut bytes).map_err(|e|format!("Could not read project: {e}"))?;
    project_json(&bytes)
}
#[cfg(windows)]
pub fn handle(request:Request,parent:Option<&winit::window::Window>)->Value{
    let result=(||->Result<Value,String>{
        let mut dialog=rfd::FileDialog::new();
        if let Some(window)=parent{dialog=dialog.set_parent(window);}
        match request{
            Request::CadWrite{kind,name,payload,..}=>{
                let data=decode_write(kind,&payload)?;
                let Some(path)=dialog.set_title(kind.title()).add_filter(kind.filter(),&[kind.extension()]).set_file_name(filename(&name,kind)).save_file()else{return Ok(json!({"status":"cancelled"}));};
                if !extension_matches(&path,kind.extension()){return Err(format!("Save with the .{} extension.",kind.extension()));}
                write_atomic(&path,&data)?;
                Ok(json!({"status":"saved","name":path.file_name().unwrap_or_default().to_string_lossy(),"kind":kind.extension()}))
            },
            Request::CadOpen{..}=>{
                let Some(path)=dialog.set_title("Open Velocity CAD project").add_filter("Velocity CAD projects",&["vcad","json"]).pick_file()else{return Ok(json!({"status":"cancelled"}));};
                let project=read_project(&path)?;
                Ok(json!({"status":"opened","project":project}))
            }
        }
    })();
    result.unwrap_or_else(|message|json!({"status":"error","message":message}))
}
#[cfg(not(windows))]
pub fn handle(_:Request,_:Option<&winit::window::Window>)->Value{json!({"status":"error","message":"Native CAD file dialogs are currently Windows-only."})}

#[cfg(test)]
mod tests{
    use super::*;
    fn project()->&'static str{r#"{"format":"velocity-cad-1","name":"Bearing mount","features":[]}"#}
    fn mesh(count:usize)->Vec<u8>{
        let mut bytes=vec![0;84+count*50];
        let header=b"Velocity CAD | millimetres";bytes[..header.len()].copy_from_slice(header);
        bytes[80..84].copy_from_slice(&(count as u32).to_le_bytes());
        bytes
    }
    #[test]fn large_mesh_native_ipc_and_bytes_round_trip(){
        let bytes=mesh(9000);let encoded=STANDARD.encode(&bytes);
        let req=json!({"cmd":"cad_write","request":1,"kind":"stl","name":"Bearing mount","payload":encoded});
        // The web shell sends cmd first; construct the same wire ordering.
        let body=format!(r#"{{"cmd":"cad_write","request":1,"kind":"stl","name":"Bearing mount","payload":"{}"}}"#,req["payload"].as_str().unwrap());
        assert!(body.len()>16384);
        let Some(Request::CadWrite{kind,payload,..})=parse_request(&body)else{panic!("native mesh message not accepted");};
        assert_eq!(decode_write(kind,&payload).unwrap(),bytes);
        assert!(parse_request(r#"{"cmd":"navigate","text":"https://example.com"}"#).is_none());
        assert!(parse_request(&format!(r#"{{"cmd":"cad_write","request":1,"kind":"stl","name":"x","payload":"{}"}}"#,"A".repeat(MAX_MESSAGE))).is_none());
    }
    #[test]fn invalid_payloads_rejected(){
        assert!(decode_write(Kind::Stl,&STANDARD.encode(mesh(0))).is_err());
        let mut bytes=mesh(1);bytes.pop();assert!(decode_write(Kind::Stl,&STANDARD.encode(bytes)).is_err());
        let mut bytes=mesh(1);bytes[84..88].copy_from_slice(&f32::NAN.to_le_bytes());assert!(decode_write(Kind::Stl,&STANDARD.encode(bytes)).is_err());
        assert!(decode_write(Kind::Project,"{}").is_err());
        assert!(decode_write(Kind::Project,project()).is_ok());
        assert_eq!(filename("CON",Kind::Project),"Velocity_CON.vcad");
        assert_eq!(filename("../part",Kind::Stl),"___part.stl");
    }
    #[test]fn save_replace_reopen_and_export(){
        let dir=std::env::temp_dir().join(format!("velocity-cad-test-{}",uuid::Uuid::new_v4()));fs::create_dir_all(&dir).unwrap();
        let path=dir.join("part.vcad");write_atomic(&path,project().as_bytes()).unwrap();
        assert_eq!(read_project(&path).unwrap()["name"],"Bearing mount");
        let updated=project().replace("Bearing mount","Updated");write_atomic(&path,updated.as_bytes()).unwrap();
        assert_eq!(read_project(&path).unwrap()["name"],"Updated");
        let stl=dir.join("part.stl");let bytes=mesh(1);write_atomic(&stl,&bytes).unwrap();assert_eq!(fs::read(stl).unwrap(),bytes);
        assert_eq!(fs::read_dir(&dir).unwrap().count(),2);fs::remove_dir_all(dir).unwrap();
    }
}
