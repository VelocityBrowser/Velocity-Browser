//! Native WebView2 controls. No global proxy, certificate overrides or page IPC.
use serde::{Deserialize, Serialize};
use std::{sync::{Arc, atomic::{AtomicU8, AtomicU64, Ordering}}, time::Duration};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use winit::event_loop::EventLoopProxy;
use crate::Event;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Control {
    pub block_notifications: bool, pub block_location: bool,
    pub block_camera: bool, pub block_microphone: bool,
    pub ultra:bool, pub youtube_saver: bool, pub youtube_pause_background: bool, pub memory_mb: u32, pub sleep_minutes: u32, pub ads: bool, pub youtube_ads: bool, pub youtube_skip: bool, pub netflix_intro_skip: bool, pub youtube_allow_ads: bool, pub twitch_ads:bool, pub twitch_accel:bool, pub trackers: bool, pub background: bool, pub gaming: bool }
impl Default for Control { fn default() -> Self { Self { block_notifications:false, block_location:false,
    block_camera:false, block_microphone:false, ultra:false, youtube_saver: true, youtube_pause_background: false, memory_mb: 512, sleep_minutes: 1, ads: true, youtube_ads: true, youtube_skip:true, netflix_intro_skip:true, youtube_allow_ads:true, twitch_ads:true,twitch_accel:true, trackers: true, background: true, gaming: true } } }
const NOTIFICATIONS:u8=1;
const LOCATION:u8=2;
const CAMERA:u8=4;
const MICROPHONE:u8=8;

impl Control {
    fn permission_mask(&self) -> u8 {
        (self.block_notifications as u8)*NOTIFICATIONS | (self.block_location as u8)*LOCATION |
        (self.block_camera as u8)*CAMERA | (self.block_microphone as u8)*MICROPHONE
    }
    pub fn normalize(&mut self) { self.youtube_pause_background=false; self.youtube_allow_ads=true; self.memory_mb = match self.memory_mb {0|512|1024|2048|4096=>self.memory_mb,_=>512}; self.sleep_minutes = match self.sleep_minutes {0|1|5|15|30=>self.sleep_minutes,_=>5}; }
    // Dedicated YouTube policy: independent of general sleep delay; keep music and calls exempt.
    pub fn youtube_due(&self, idle: Duration, pressure: bool) -> bool {
        self.sleep_minutes>0 && self.youtube_saver && idle >= Duration::from_secs(if self.ultra || pressure {10} else {20})
    }
    pub fn flags(&self) -> u8 { self.ads as u8 | ((self.trackers as u8)<<1) | ((self.twitch_ads as u8)<<2) | 8 }
    // YouTube requests are allowed for playback compatibility; media controls are independent.
    pub fn youtube_acceleration(&self)->bool { self.youtube_ads }
    pub fn youtube_cosmetic(&self)->bool { false }
    pub fn low(&self, idle: Duration, pressure: bool) -> bool { (self.background || self.gaming || self.ultra || pressure) && idle.as_secs() >= if self.gaming || self.ultra || pressure {0} else {10} }
    pub fn due(&self, idle: Duration) -> bool { self.sleep_minutes > 0 && idle >= Duration::from_secs(u64::from(self.sleep_minutes)*60) }
    pub fn discard_due(&self, idle: Duration, pressure: bool) -> bool { self.sleep_minutes > 0 && ((self.ultra && idle>=Duration::from_secs(20)) || (pressure && idle >= Duration::from_secs(10)) || (self.gaming && self.due(idle))) }
}
// A recently suspended tab must remain parked until its discard probe
// cooldown has expired, including when memory pressure fluctuates.
pub fn discard_retry_due(since_last_probe: Option<Duration>) -> bool {
    since_last_probe.is_none_or(|elapsed| elapsed >= Duration::from_secs(15))
}
#[cfg(test)]
#[test]
fn discard_probe_cooldown() {
    assert!(discard_retry_due(None));
    assert!(!discard_retry_due(Some(Duration::from_secs(5))));
    assert!(!discard_retry_due(Some(Duration::from_secs(14))));
    assert!(discard_retry_due(Some(Duration::from_secs(15))));
}
#[derive(Clone, Default)]
pub struct Filter { permissions:Arc<AtomicU8>, pub flags: Arc<AtomicU8>, pub ads: Arc<AtomicU64>, pub trackers: Arc<AtomicU64>, lists: Arc<std::sync::Mutex<DomainRules>> }
impl Filter { pub fn configure(&self, c: &Control) { self.permissions.store(c.permission_mask(),Ordering::Relaxed);self.flags.store(c.flags(),Ordering::Relaxed); } pub fn counts(&self)->(u64,u64){(self.ads.load(Ordering::Relaxed),self.trackers.load(Ordering::Relaxed))} }
// Deliberately small, conservative domain list; no first-party video or login domains.
const ADS: &[&str] = &["doubleclick.net","googlesyndication.com","googleadservices.com","adnxs.com","adform.net","adsrvr.org","pubmatic.com","rubiconproject.com","openx.net","criteo.com","criteo.net","taboola.com","outbrain.com","smartadserver.com","adroll.com","yieldmo.com","bidswitch.net","casalemedia.com"];
const TRACKERS: &[&str] = &["google-analytics.com","analytics.google.com","googletagmanager.com","scorecardresearch.com","quantserve.com","hotjar.com","hotjar.io","clarity.ms","mouseflow.com","fullstory.com","segment.io","segment.com","mixpanel.com","amplitude.com","demdex.net","bluekai.com","mathtag.com"];
fn domain_match(host:&str, rule:&str)->bool {host==rule || host.strip_suffix(rule).is_some_and(|p|p.ends_with('.'))}
fn classify(uri:&str, flags:u8)->u8 { let Ok(u)=url::Url::parse(uri) else{return 0}; if !matches!(u.scheme(),"http"|"https"){return 0;} let Some(h)=u.host_str() else{return 0}; classify_host(h.trim_end_matches('.'),flags) }
fn classify_host(h:&str,flags:u8)->u8 { if flags&4!=0 && ["amazon-adsystem.com","ads.twitch.tv","twitchads.com"].iter().any(|r|domain_match(h,r)){1}else if flags&1!=0 && ADS.iter().any(|r|domain_match(h,r)){1}else if flags&2!=0 && TRACKERS.iter().any(|r|domain_match(h,r)){2}else{0} }
// Match the actual top-level web origin, not arbitrary URL text or ad request host.
pub fn youtube_filter_site(uri:&str)->bool {
    url::Url::parse(uri).ok().filter(|u|matches!(u.scheme(),"http"|"https"))
        .and_then(|u|u.host_str().map(|h|h.trim_end_matches('.').to_owned()))
        .is_some_and(|h|domain_match(&h,"youtube.com") || domain_match(&h,"youtu.be") || domain_match(&h,"youtube-nocookie.com"))
}
fn request_flags(flags:u8, page:&str)->u8 {
    if youtube_filter_site(page) {0} else {flags&7}
}
pub fn youtube_video_site(uri:&str)->bool {
    url::Url::parse(uri).ok().and_then(|u|u.host_str().map(|s|s.to_owned())).is_some_and(|h|matches!(h.as_str(),"youtube.com"|"www.youtube.com"|"m.youtube.com"))
}
pub fn protected_site(uri:&str)->bool {url::Url::parse(uri).ok().and_then(|u|u.host_str().map(|s|s.to_owned())).is_some_and(|h|["discord.com","discordapp.com","meet.google.com","teams.microsoft.com","teams.live.com","zoom.us","web.whatsapp.com","messenger.com","slack.com","spotify.com","soundcloud.com","twitch.tv","youtube.com","music.youtube.com"].iter().any(|r|domain_match(&h,r)))}
#[derive(Clone, Copy, Default, Debug, Serialize)]
pub struct Usage { pub memory_mb: u64, pub working_set_mb:u64, pub private_working_set:bool, pub app_mb:u64, pub engine_mb:u64, pub cpu: f32, pub processes: usize, pub available: bool }
#[cfg(windows)]
fn private_bytes(pid:Pid)->Option<u64>{
    use windows::Win32::{Foundation::CloseHandle,System::{Threading::{OpenProcess,PROCESS_QUERY_LIMITED_INFORMATION},ProcessStatus::{GetProcessMemoryInfo,PROCESS_MEMORY_COUNTERS,PROCESS_MEMORY_COUNTERS_EX2}}};
    unsafe{
        let h=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,false,pid.as_u32()).ok()?;
        let mut info=PROCESS_MEMORY_COUNTERS_EX2::default();
        let size=std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
        info.cb=size;
        let result=GetProcessMemoryInfo(h,(&mut info as *mut PROCESS_MEMORY_COUNTERS_EX2).cast::<PROCESS_MEMORY_COUNTERS>(),size);
        let _=CloseHandle(h);
        result.ok().filter(|_|info.cb==size).map(|_|info.PrivateWorkingSetSize as u64)
    }
}
#[cfg(not(windows))]
fn private_bytes(_:Pid)->Option<u64>{None}
fn descendants(sys:&System,root:Pid)->Vec<Pid>{
    let mut ids=std::collections::HashSet::from([root]);
    loop{
        let before=ids.len();
        for (pid,p) in sys.processes(){
            if p.parent().is_some_and(|parent|ids.contains(&parent)&&sys.process(parent).is_some_and(|a|p.start_time()>=a.start_time())){ids.insert(*pid);}
        }
        if ids.len()==before{break;}
    }
    ids.into_iter().collect()
}
// Between discovery passes check only the sampled processes. Revalidate
// their ancestry to reject exited parents and re-used PIDs, bounding cycles.
fn still_in_tree(sys: &System, root: Pid, mut pid: Pid, depth: usize) -> bool {
    if pid == root { return true; }
    for _ in 0..depth {
        let Some(child) = sys.process(pid) else { return false };
        let Some(parent) = child.parent() else { return false };
        let Some(process) = sys.process(parent) else { return false };
        if process.start_time() > child.start_time() { return false; }
        if parent == root { return true; }
        pid = parent;
    }
    false
}
pub fn monitor(proxy: EventLoopProxy<Event>) {
    std::thread::spawn(move || {
        let mut sys=System::new();
        let root=Pid::from_u32(std::process::id());
        let cores=std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1) as f32;
        let refresh=ProcessRefreshKind::nothing().with_memory().with_cpu();
        let mut ids=vec![root];let mut tick=0u64;
        loop {
            // Discover new renderer processes every 15 seconds, sample known ones every 5.
            if tick%3==0 {
                sys.refresh_processes_specifics(ProcessesToUpdate::All,true,refresh);
                ids=descendants(&sys,root);
            }else{
                sys.refresh_processes_specifics(ProcessesToUpdate::Some(&ids),true,refresh);
                let depth = ids.len();
                ids.retain(|&pid| still_in_tree(&sys, root, pid, depth));
            }
            let(mut resident,mut private,mut app_resident,mut app_private,mut cpu,mut n,mut complete)=(0u64,0u64,0u64,0u64,0f32,0usize,true);
            for &pid in &ids {
                if let Some(p)=sys.process(pid){
                    let bytes=p.memory();resident=resident.saturating_add(bytes);
                    if pid==root{app_resident=bytes;}
                    if let Some(bytes)=private_bytes(pid){private=private.saturating_add(bytes);if pid==root{app_private=bytes;}}else{complete=false;}
                    cpu+=p.cpu_usage();n+=1;
                }
            }
            let available=sys.process(root).is_some();
            let use_private=available&&complete&&n>0;
            let total=if use_private{private}else{resident};
            let app=if use_private{app_private}else{app_resident};
            let usage=Usage{memory_mb:total/1048576,working_set_mb:resident/1048576,private_working_set:use_private,app_mb:app/1048576,engine_mb:total.saturating_sub(app)/1048576,cpu:(cpu/cores).clamp(0.,100.),processes:n,available};
            if proxy.send_event(Event::Usage(usage)).is_err(){break;}
            tick=tick.wrapping_add(1);std::thread::sleep(Duration::from_secs(5));
        }
    });
}

#[cfg(windows)]
mod native {
    use super::*;
    use wry::{WebView, WebViewExtWindows, MemoryUsageLevel};
    use webview2_com::{Microsoft::Web::WebView2::Win32::*, WebResourceRequestedEventHandler, TrySuspendCompletedHandler, AcceleratorKeyPressedEventHandler, ContainsFullScreenElementChangedEventHandler, FaviconChangedEventHandler, GetFaviconCompletedHandler, CapturePreviewCompletedHandler, IsDocumentPlayingAudioChangedEventHandler, ZoomFactorChangedEventHandler, DownloadStartingEventHandler, StateChangedEventHandler, HistoryChangedEventHandler, SourceChangedEventHandler, take_pwstr};
    use windows::{core::{Interface, PCWSTR, PWSTR, w}, Win32::System::Com::IStream};
    pub fn install(v:&WebView, filter:Filter, lite:crate::youtube::PlayerRequest)->windows::core::Result<()> { unsafe {
        let web=v.webview(); let env=v.environment();
        let permissions=filter.permissions.clone();
        // Modern WebView2 observes requests initiated by service workers, shared
        // workers and cross-origin frames too. Older engines retain document filtering.
        let modern=web.cast::<ICoreWebView2_22>().and_then(|w|w.AddWebResourceRequestedFilterWithRequestSourceKinds(
            w!("*"),COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL));
        if modern.is_err(){web.AddWebResourceRequestedFilter(w!("*"),COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;}
        let handler=WebResourceRequestedEventHandler::create(Box::new(move |sender,args| {
            let Some(args)=args else{return Ok(())};
            let configured=filter.flags.load(Ordering::Relaxed);
            if configured&7==0 && !lite.pending(){return Ok(())}
            // Most requests are not advertisements: avoid querying the tab source for them.
            let request=args.Request()?;let mut raw=PWSTR::null();request.Uri(&mut raw)?;let uri=take_pwstr(raw);
            // A WebView2 navigation can discard a caller-supplied Referer.
            // Identify Velocity at request time, only for the exact pending
            // top-level player URL. Header errors must not skip filtering.
            if lite.take(&uri) {
                let _ = request.Headers().and_then(|headers|
                    headers.SetHeader(w!("Referer"),w!("https://velocity-browser.9pkz5dk1jn42/")));
            }
            if configured&7==0{return Ok(())}
            let kind=filter.classify(&uri,configured&7);if kind==0{return Ok(())};
            let page=sender.and_then(|core| {let mut source=PWSTR::null();core.Source(&mut source).ok()?;Some(take_pwstr(source))}).unwrap_or_default();
            if request_flags(configured,&page)==0{return Ok(())}
            let response=env.CreateWebResourceResponse(None::<&IStream>,403,w!("Blocked by Velocity"),w!("Cache-Control: no-store\r\nContent-Type: text/plain\r\n"))?;
            args.SetResponse(&response)?; if kind==1{filter.ads.fetch_add(1,Ordering::Relaxed);}else{filter.trackers.fetch_add(1,Ordering::Relaxed);} Ok(())
        }));let mut token=0i64;web.add_WebResourceRequested(&handler,&mut token)?;
        // Apply a live, per-request deny only. Never silently grant access or
        // persist denials in the profile after the user turns a switch off.
        let deny=webview2_com::PermissionRequestedEventHandler::create(Box::new(move |_,args| {
            let Some(args)=args else{return Ok(())};
            let mask=permissions.load(Ordering::Relaxed);
            if mask==0{return Ok(());}
            let mut kind=Default::default();
            args.PermissionKind(&mut kind)?;
            let bit=match kind {
                COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS=>NOTIFICATIONS,
                COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION=>LOCATION,
                COREWEBVIEW2_PERMISSION_KIND_CAMERA=>CAMERA,
                COREWEBVIEW2_PERMISSION_KIND_MICROPHONE=>MICROPHONE,
                _=>return Ok(()),
            };
            if mask & bit != 0 {
                args.cast::<ICoreWebView2PermissionRequestedEventArgs3>()?.SetSavesInProfile(false)?;
                args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
            }
            Ok(())
        }));
        let mut token=0i64;
        web.add_PermissionRequested(&deny,&mut token)?;
        Ok(())
    }}
    pub fn mute(v:&WebView,on:bool)->windows::core::Result<()> {unsafe{v.webview().cast::<ICoreWebView2_8>()?.SetIsMuted(on)}}
    pub fn watch_zoom(v:&WebView,proxy:EventLoopProxy<Event>,id:u64,generation:u64)->windows::core::Result<()> {unsafe{let core=v.webview();core.Settings()?.SetIsZoomControlEnabled(true)?;let handler=ZoomFactorChangedEventHandler::create(Box::new(move |sender,_|{if let Some(controller)=sender{let mut z=0.;controller.ZoomFactor(&mut z)?;if z.is_finite(){let _=proxy.send_event(Event::ZoomChanged(id,generation,(z*100.).round().clamp(25.,500.) as u16));}}Ok(())}));let mut token=0i64;v.controller().add_ZoomFactorChanged(&handler,&mut token)?;Ok(())}}
    struct PendingDownload {
        args:ICoreWebView2DownloadStartingEventArgs,
        deferral:ICoreWebView2Deferral,
        proxy:EventLoopProxy<Event>,
        count:std::rc::Rc<std::cell::Cell<usize>>,
    }
    struct TrackedDownload {
        op:ICoreWebView2DownloadOperation,
        count:std::rc::Rc<std::cell::Cell<usize>>,
        last:Option<(i64,i64,&'static str)>,
        evidence:SavedFileEvidence,
        recovered_at:Option<std::time::Instant>,
        state_token:Option<i64>,
        count_held:bool,
    }
    impl TrackedDownload {
        fn release_count(&mut self){
            if self.count_held{
                self.count.set(self.count.get().saturating_sub(1));self.count_held=false;
            }
        }
    }
    // Check a freshly written final file only when the engine reports all
    // expected bytes. A percentage or an existing filename on its own is
    // not enough; neither partial files nor old overwritten files qualify.
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    struct FileStamp { len:u64, created:u64, written:u64 }
    impl FileStamp {
        fn from_metadata(m:&std::fs::Metadata)->Option<Self>{
            use std::os::windows::fs::MetadataExt;
            if !m.is_file()||m.file_attributes()&0x400!=0{return None;}
            Some(Self{len:m.file_size(),created:m.creation_time(),written:m.last_write_time()})
        }
    }
    #[derive(Clone,Copy)]
    enum BeforeFile { Missing, Existing(FileStamp), Unavailable }
    struct SavedFileEvidence {
        path:std::path::PathBuf,
        before:BeforeFile,
        stable:Option<(FileStamp,std::time::Instant)>,
        last_probe:Option<std::time::Instant>,
    }
    impl SavedFileEvidence {
        fn new(path:std::path::PathBuf)->Self{
            let before=match std::fs::symlink_metadata(&path){
                Ok(m)=>FileStamp::from_metadata(&m).map_or(BeforeFile::Unavailable,BeforeFile::Existing),
                Err(e) if e.kind()==std::io::ErrorKind::NotFound=>BeforeFile::Missing,
                Err(_)=>BeforeFile::Unavailable,
            };
            Self{path,before,stable:None,last_probe:None}
        }
        fn reset(&mut self){self.stable=None;self.last_probe=None;}
        fn final_stamp(&self,expected:u64)->Option<FileStamp>{
            use std::os::windows::fs::OpenOptionsExt;
            if matches!(self.before,BeforeFile::Unavailable)||self.path.extension().is_some_and(|x|x.eq_ignore_ascii_case("crdownload")){return None;}
            let mut part=self.path.as_os_str().to_os_string();part.push(".crdownload");
            if !matches!(std::fs::symlink_metadata(std::path::PathBuf::from(part)),Err(e) if e.kind()==std::io::ErrorKind::NotFound){return None;}
            let first=FileStamp::from_metadata(&std::fs::symlink_metadata(&self.path).ok()?)?;
            if first.len!=expected||matches!(self.before,BeforeFile::Existing(old) if old==first){return None;}
            // Holding an exclusive read handle briefly proves no writer still
            // has the final file open. No contents are read or changed.
            let file=std::fs::OpenOptions::new().read(true).share_mode(0).open(&self.path).ok()?;
            let opened=FileStamp::from_metadata(&file.metadata().ok()?)?;
            if opened!=first{return None;}
            Some(opened)
        }
        fn observe(&mut self,reported:&std::path::Path,received:i64,total:i64,now:std::time::Instant)->bool{
            if total<=0||received!=total||reported!=self.path.as_path(){self.reset();return false;}
            if self.last_probe.is_some_and(|last|now.saturating_duration_since(last)<Duration::from_millis(750)){return false;}
            self.last_probe=Some(now);
            let Some(stamp)=self.final_stamp(total as u64)else{self.stable=None;return false;};
            if let Some((previous,since))=self.stable{
                if previous==stamp{return now.saturating_duration_since(since)>=Duration::from_secs(2);}
            }
            self.stable=Some((stamp,now));false
        }
    }
    static ACTIVE_DOWNLOADS:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
    static POLL_QUEUED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
    // The timer only wakes the UI thread while operations exist. All COM calls
    // stay on the WebView's owning thread. Native completion remains authoritative.
    pub fn schedule_download_poll(proxy:&EventLoopProxy<Event>){
        if ACTIVE_DOWNLOADS.load(Ordering::Acquire)&&!POLL_QUEUED.swap(true,Ordering::AcqRel){
            if proxy.send_event(Event::DownloadPoll).is_err(){POLL_QUEUED.store(false,Ordering::Release);}
        }
    }
    thread_local! {
        static PROMPTS:std::cell::RefCell<std::collections::HashMap<String,PendingDownload>>=Default::default();
        static OPERATIONS:std::cell::RefCell<std::collections::HashMap<String,TrackedDownload>>=Default::default();
    }
    pub fn watch_downloads(v:&WebView,proxy:EventLoopProxy<Event>,count:std::rc::Rc<std::cell::Cell<usize>>)->windows::core::Result<()> {unsafe{
        let web=v.webview().cast::<ICoreWebView2_4>()?;
        let handler=DownloadStartingEventHandler::create(Box::new(move |sender,args|{
            let Some(args)=args else{return Ok(());};
            let mut raw=PWSTR::null();args.ResultFilePath(&mut raw)?;let path=take_pwstr(raw);
            // The Web Store's Add to Chrome button produces a CRX download in
            // WebView2. Route only official listing/package downloads through
            // Velocity's signature and permission-review flow, without Save As.
            if let Some(core)=sender{
                let mut page=PWSTR::null();
                if core.Source(&mut page).is_ok(){
                    let source=take_pwstr(page);
                    let uri=args.DownloadOperation().and_then(|op|{
                        let mut raw=PWSTR::null();op.Uri(&mut raw)?;Ok(take_pwstr(raw))
                    }).unwrap_or_default();
                    if let Some((id,offered))=crate::store::store_download_request(&source,&uri,&path){
                        args.SetCancel(true)?;
                        let _=proxy.send_event(Event::StoreInstallRequested(id,offered));
                        return Ok(());
                    }
                }
            }
            let deferral=args.GetDeferral()?;let id=uuid::Uuid::new_v4().to_string();
            count.set(count.get().saturating_add(1));
            PROMPTS.with(|p|p.borrow_mut().insert(id.clone(),PendingDownload{args:args.clone(),deferral:deferral.clone(),proxy:proxy.clone(),count:count.clone()}));
            if proxy.send_event(Event::DownloadPrompt(id.clone(),path)).is_err(){
                PROMPTS.with(|p|p.borrow_mut().remove(&id));count.set(count.get().saturating_sub(1));let _=args.SetCancel(true);let _=deferral.Complete();
            }Ok(())
        }));let mut token=0i64;web.add_DownloadStarting(&handler,&mut token)?;Ok(())
    }}
    pub fn choose_download(id:&str,suggested:&str){unsafe{
        let Some(p)=PROMPTS.with(|m|m.borrow_mut().remove(id)) else{return;};
        let suggested=std::path::PathBuf::from(suggested);
        let name=suggested.file_name().and_then(|s|s.to_str()).unwrap_or("download").to_owned();
        let dir=std::env::var_os("USERPROFILE").map(std::path::PathBuf::from).map(|x|x.join("Downloads")).filter(|x|x.is_dir()).or_else(||suggested.parent().map(std::path::Path::to_path_buf));
        let mut dialog=rfd::FileDialog::new().set_title("Save download as").set_file_name(&name);
        if let Some(dir)=dir{dialog=dialog.set_directory(dir);}
        let chosen=dialog.save_file();
        let started=(||->windows::core::Result<bool>{
            let Some(path)=chosen else{return Ok(false);};
            if !path.is_absolute(){return Ok(false);}
            let op=p.args.DownloadOperation()?;let mut raw=PWSTR::null();op.Uri(&mut raw)?;let url=take_pwstr(raw);
            let evidence=SavedFileEvidence::new(path.clone());
            let name=windows::core::HSTRING::from(path.as_os_str());p.args.SetResultFilePath(&name)?;p.args.SetHandled(true)?;
            // Also listen to state notifications; the poll remains a fallback
            // if an event arrives without a sender or doesn't arrive at all.
            let state_proxy=p.proxy.clone();
            let handler=StateChangedEventHandler::create(Box::new(move|_,_|{schedule_download_poll(&state_proxy);Ok(())}));
            let mut token=0i64;
            let state_token=op.add_StateChanged(&handler,&mut token).ok().map(|_|token);
            OPERATIONS.with(|m|m.borrow_mut().insert(id.to_owned(),TrackedDownload{op,count:p.count.clone(),last:None,evidence,recovered_at:None,state_token,count_held:true}));
            ACTIVE_DOWNLOADS.store(true,Ordering::Release);
            let _=p.proxy.send_event(Event::DownloadStart(id.to_owned(),url,path.to_string_lossy().into_owned()));Ok(true)
        })().unwrap_or(false);
        if !started{p.count.set(p.count.get().saturating_sub(1));let _=p.args.SetCancel(true);}
        if p.deferral.Complete().is_err()&&started{
            finish_download(id);
            let _=p.proxy.send_event(Event::DownloadUpdate(id.to_owned(),0,0,"Interrupted",None));
        }else if started{schedule_download_poll(&p.proxy);}
    }}
    fn finish_download(id:&str){
        if let Some(mut d)=OPERATIONS.with(|m|m.borrow_mut().remove(id)){
            d.release_count();
            if let Some(token)=d.state_token{unsafe{let _=d.op.remove_StateChanged(token);}}
        }
        ACTIVE_DOWNLOADS.store(OPERATIONS.with(|m|!m.borrow().is_empty()),Ordering::Release);
    }
    fn download_status(state:COREWEBVIEW2_DOWNLOAD_STATE,reason:COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON)->&'static str{
        if state==COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED{"Completed"}
        else if state==COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS{"Downloading"}
        else if reason==COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED{"Paused"}
        else if reason==COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED{"Cancelled"}
        else{"Interrupted"}
    }
    pub fn poll_downloads(proxy:&EventLoopProxy<Event>){unsafe{
        POLL_QUEUED.store(false,Ordering::Release);
        // Clone handles first: native calls may dispatch messages. No RefCell
        // borrow is held across a COM call.
        let ops:Vec<_>=OPERATIONS.with(|m|m.borrow().iter().map(|(id,d)|(id.clone(),d.op.clone())).collect());
        for (id,op) in ops{
            let mut state=COREWEBVIEW2_DOWNLOAD_STATE::default();
            if op.State(&mut state).is_err(){continue;}
            let mut reason=COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON::default();
            if state==COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED&&op.InterruptReason(&mut reason).is_err(){continue;}
            let mut status=download_status(state,reason);
            let previous=OPERATIONS.with(|m|m.borrow().get(&id).and_then(|d|d.last));
            let mut received=previous.map_or(0,|v|v.0);let mut total=previous.map_or(-1,|v|v.1);
            let _=op.BytesReceived(&mut received);let _=op.TotalBytesToReceive(&mut total);
            if status=="Completed"&&received==0&&total>0{received=total;}
            let mut raw=PWSTR::null();
            let path=if (status=="Completed"||(status=="Downloading"&&received==total&&total>0))&&op.ResultFilePath(&mut raw).is_ok(){Some(std::path::PathBuf::from(take_pwstr(raw)))}else{None};
            // WebView2 can leave a transfer IN_PROGRESS after the final file
            // is saved. Only recover that display state with positive local
            // evidence, never based on elapsed time or a rounded percentage.
            let now=std::time::Instant::now();
            let mut retire_recovered=false;
            if status=="Downloading"{
                let recovered=OPERATIONS.with(|m|{
                    let mut m=m.borrow_mut();let Some(d)=m.get_mut(&id)else{return false;};
                    if let Some(since)=d.recovered_at{
                        retire_recovered=now.saturating_duration_since(since)>=Duration::from_secs(20);
                        return true;
                    }
                    let Some(path)=path.as_ref()else{d.evidence.reset();return false;};
                    d.evidence.observe(path,received,total,now)
                });
                if recovered{
                    // Recheck the native state before announcing a saved file:
                    // a late error/cancellation wins over local evidence.
                    let mut current=COREWEBVIEW2_DOWNLOAD_STATE::default();
                    if op.State(&mut current).is_err()||current!=COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS{continue;}
                    status="Saved";
                    OPERATIONS.with(|m|if let Some(d)=m.borrow_mut().get_mut(&id){
                        if d.recovered_at.is_none(){d.recovered_at=Some(now);d.release_count();}
                    });
                }
            }else if status=="Paused"{
                OPERATIONS.with(|m|if let Some(d)=m.borrow_mut().get_mut(&id){
                    d.recovered_at=None;d.evidence.reset();
                    if !d.count_held{d.count.set(d.count.get().saturating_add(1));d.count_held=true;}
                });
            }
            // Keep watching native state for 20 seconds after a recovered
            // save, so a late native interruption can still correct the UI.
            // Dropping a tracking handle does not cancel or resume a download.
            let terminal=status!="Downloading"&&status!="Paused"&&status!="Saved";
            let snapshot=(received,total,status);
            let changed=OPERATIONS.with(|m|{
                let mut m=m.borrow_mut();let Some(d)=m.get_mut(&id)else{return false;};
                if d.last==Some(snapshot){return false;}d.last=Some(snapshot);true
            });
            if terminal||retire_recovered{finish_download(&id);}
            if !changed{continue;}
            let path=if status=="Completed"||status=="Saved"{path}else{None};
            let _=proxy.send_event(Event::DownloadUpdate(id,received,total,status,path));
        }
    }}
    pub fn download_action(id:&str,action:&str)->Result<(),String>{unsafe{
        let op=OPERATIONS.with(|m|m.borrow().get(id).map(|d|d.op.clone())).ok_or("Download is no longer active.")?;
        match action{"pause"=>op.Pause(),"resume"=>op.Resume(),"cancel"=>op.Cancel(),_=>return Err("Unknown download action.".into())}.map_err(|e|e.to_string())
    }}
    #[cfg(test)] mod download_tests{
        use super::*;
        #[test]fn paused_is_not_terminal(){
            assert_eq!(download_status(COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED,COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED),"Paused");
            assert_eq!(download_status(COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED,COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED),"Cancelled");
            assert_eq!(download_status(COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS,Default::default()),"Downloading");
            assert_eq!(download_status(COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED,Default::default()),"Completed");
        }
        fn directory()->std::path::PathBuf{
            let p=std::env::temp_dir().join(format!("velocity-dl-proof-{}",uuid::Uuid::new_v4()));
            std::fs::create_dir_all(&p).unwrap();p
        }
        #[test]fn verifies_new_closed_final_file_but_not_a_partial_or_open_file(){
            use std::os::windows::fs::OpenOptionsExt;
            let dir=directory();let file=dir.join("installer.exe");let partial=dir.join("installer.exe.crdownload");
            let mut ev=SavedFileEvidence::new(file.clone());let t=std::time::Instant::now();
            std::fs::write(&partial,[0u8;8]).unwrap();
            assert!(!ev.observe(&file,8,8,t));
            std::fs::write(&file,[0u8;8]).unwrap();
            assert!(!ev.observe(&file,8,8,t+Duration::from_secs(1)));
            std::fs::remove_file(&partial).unwrap();
            let handle=std::fs::OpenOptions::new().write(true).share_mode(0).open(&file).unwrap();
            assert!(!ev.observe(&file,8,8,t+Duration::from_secs(2)));drop(handle);
            assert!(!ev.observe(&file,8,8,t+Duration::from_secs(3)));
            assert!(!ev.observe(&file,8,8,t+Duration::from_secs(4)));
            assert!(ev.observe(&file,8,8,t+Duration::from_secs(5)));
            assert!(!ev.observe(&file,7,8,t+Duration::from_secs(6)));
            std::fs::remove_dir_all(dir).unwrap();
        }
        #[test]fn rejects_existing_files_wrong_paths_wrong_sizes_and_unknown_length(){
            let dir=directory();let file=dir.join("existing.exe");let other=dir.join("other.exe");
            std::fs::write(&file,[1u8;8]).unwrap();
            let mut ev=SavedFileEvidence::new(file.clone());let t=std::time::Instant::now();
            assert!(!ev.observe(&file,8,8,t));
            assert!(!ev.observe(&file,8,8,t+Duration::from_secs(4)));
            let mut fresh=SavedFileEvidence::new(other.clone());
            std::fs::write(&other,[1u8;7]).unwrap();
            assert!(!fresh.observe(&other,8,8,t));
            assert!(!fresh.observe(&other,8,8,t+Duration::from_secs(4)));
            assert!(!fresh.observe(&file,8,8,t+Duration::from_secs(5)));
            assert!(!fresh.observe(&other,7,-1,t+Duration::from_secs(6)));
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
    pub fn downloads(v:&WebView)->windows::core::Result<()> {unsafe{v.webview().cast::<ICoreWebView2_9>()?.OpenDefaultDownloadDialog()}}
    // Capture the active WebView viewport, not the desktop or other browser tabs.
    pub fn capture_page(v:&WebView,done:impl FnOnce(Result<Vec<u8>,String>)+'static)->windows::core::Result<()> {unsafe{
        use windows::Win32::System::Com::{StructuredStorage::CreateStreamOnHGlobal,STREAM_SEEK_SET};
        let stream=CreateStreamOnHGlobal(Default::default(),true)?;
        let reader=stream.clone();
        let handler=CapturePreviewCompletedHandler::create(Box::new(move |status|{
            let result=(||->Result<Vec<u8>,String>{
                status.map_err(|e|format!("Screenshot failed: {e}"))?;
                reader.Seek(0,STREAM_SEEK_SET,None).map_err(|e|e.to_string())?;
                let mut bytes=Vec::new();let mut chunk=[0u8;32768];
                loop {
                    let mut size=0u32;
                    reader.Read(chunk.as_mut_ptr().cast(),chunk.len() as u32,Some(&mut size)).ok().map_err(|e|e.to_string())?;
                    if size as usize>chunk.len(){return Err("Invalid screenshot stream.".into());}
                    bytes.extend_from_slice(&chunk[..size as usize]);
                    if bytes.len()>20*1024*1024{return Err("Screenshot exceeds 20 MB.".into());}
                    if size==0{break;}
                }
                if !bytes.starts_with(b"\x89PNG\r\n\x1a\n"){return Err("No valid screenshot returned by WebView2.".into());}
                Ok(bytes)
            })();
            done(result);Ok(())
        }));
        v.webview().CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,&stream,&handler)
    }}
    fn fetch_favicon(core:&ICoreWebView2,proxy:EventLoopProxy<Event>,id:u64,generation:u64)->windows::core::Result<()> {unsafe{
        let mut raw=PWSTR::null();core.Source(&mut raw)?;
        let source=take_pwstr(raw);
        let icon=core.cast::<ICoreWebView2_15>()?;
        let handler=GetFaviconCompletedHandler::create(Box::new(move |status,stream|{
            let data=(||{
                status.ok()?;
                let stream=stream?;
                let mut bytes=Vec::new();
                loop {
                    let mut chunk=[0u8;4096];let mut read=0u32;
                    stream.Read(chunk.as_mut_ptr().cast(),chunk.len() as u32,Some(&mut read)).ok().ok()?;
                    if read as usize>chunk.len(){return None;}
                    bytes.extend_from_slice(&chunk[..read as usize]);
                    if bytes.len()>256*1024{return None;}
                    if read==0{break;}
                }
                crate::artwork::favicon(&bytes)
            })();
            let _=proxy.send_event(Event::Favicon(id,generation,source.clone(),data));Ok(())
        }));
        icon.GetFavicon(COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG,&handler)
    }}
    pub fn request_favicon(v:&WebView,proxy:EventLoopProxy<Event>,id:u64,generation:u64)->windows::core::Result<()>{
        fetch_favicon(&v.webview(),proxy,id,generation)
    }
    pub fn watch_media(v:&WebView,proxy:EventLoopProxy<Event>,id:u64,generation:u64)->windows::core::Result<()> {unsafe{
        let core=v.webview();
        let p=proxy.clone();
        let audio=IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |sender,_|{
            if let Some(sender)=sender{let mut flag=Default::default();sender.cast::<ICoreWebView2_8>()?.IsDocumentPlayingAudio(&mut flag)?;let _=p.send_event(Event::AudioChanged(id,generation,flag.as_bool()));}
            Ok(())
        }));
        let mut token=0i64;core.cast::<ICoreWebView2_8>()?.add_IsDocumentPlayingAudioChanged(&audio,&mut token)?;
        let icon=FaviconChangedEventHandler::create(Box::new(move |sender,_|{
            if let Some(sender)=sender{let _=fetch_favicon(&sender,proxy.clone(),id,generation);}
            Ok(())
        }));
        let mut token=0i64;core.cast::<ICoreWebView2_15>()?.add_FaviconChanged(&icon,&mut token)?;
        Ok(())
    }}
    // Native top-level navigation events also fire for same-document SPA transitions.
    pub fn watch_navigation(v:&WebView,proxy:EventLoopProxy<Event>,id:u64,generation:u64)->windows::core::Result<()> {unsafe{
        let core=v.webview();
        let p=proxy.clone();
        let history=HistoryChangedEventHandler::create(Box::new(move |_,_|{
            let _=p.send_event(Event::NavigationChanged(id,generation,false));Ok(())
        }));
        let mut token=0i64;core.add_HistoryChanged(&history,&mut token)?;
        let source=SourceChangedEventHandler::create(Box::new(move |_,args|{
            if let Some(args)=args{
                let mut new_document=Default::default();
                args.IsNewDocument(&mut new_document)?;
                if !new_document.as_bool(){let _=proxy.send_event(Event::NavigationChanged(id,generation,true));}
            }
            Ok(())
        }));
        let mut token=0i64;core.add_SourceChanged(&source,&mut token)?;
        Ok(())
    }}
    pub fn navigation_title(v:&WebView)->Option<String>{unsafe{
        let mut raw=PWSTR::null();v.webview().DocumentTitle(&mut raw).ok()?;Some(take_pwstr(raw))
    }}
    pub fn watch_fullscreen(v:&WebView,proxy:EventLoopProxy<Event>,id:u64,generation:u64)->windows::core::Result<()> {unsafe{
        let handler=ContainsFullScreenElementChangedEventHandler::create(Box::new(move |sender,_|{
            if let Some(core)=sender {let mut flag=Default::default();core.ContainsFullScreenElement(&mut flag)?;let _=proxy.send_event(Event::SiteFullscreen(id,generation,flag.as_bool()));}
            Ok(())
        }));
        let mut token=0i64;v.webview().add_ContainsFullScreenElementChanged(&handler,&mut token)?;Ok(())
    }}
    pub fn shortcuts(v:&WebView,proxy:EventLoopProxy<Event>,id:u64,generation:u64)->windows::core::Result<()> {unsafe{
        use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
        let handler=AcceleratorKeyPressedEventHandler::create(Box::new(move |_,args|{
            let Some(args)=args else{return Ok(())};
            let mut kind=Default::default();args.KeyEventKind(&mut kind)?;
            if kind!=COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && kind!=COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN{return Ok(());}
            let mut key=0u32;args.VirtualKey(&mut key)?;
            let ctrl=GetKeyState(0x11)<0;let alt=GetKeyState(0x12)<0;let shift=GetKeyState(0x10)<0;
            let action=match (ctrl,alt,shift,key){
                (true,false,false,0x54)=>"new",(true,false,true,0x54)=>"reopen",(true,false,false,0x57)=>"close",
                (true,false,false,0x4c)=>"address",(true,false,false,0x52)=>"reload",(true,false,false,0x48)=>"history",
                (true,false,false,0x44)=>"bookmark",(true,false,false,0x4a)=>"downloads",(true,false,false,0x46)=>"find",
                (true,false,false,0x20)=>"tabs",(true,false,false,0x09)=>"next",(true,false,true,0x09)=>"previous",
                (false,true,false,0x46)=>"menu",(false,true,false,0x50)=>"settings",(false,false,false,0x7a)=>"fullscreen",
                _=>return Ok(())};
            args.SetHandled(true)?;
            let mut lparam=0i32;let _=args.KeyEventLParam(&mut lparam);
            if lparam & (1<<30)==0{let _=proxy.send_event(Event::Shortcut(id,generation,action.into()));}Ok(())
        }));let mut token=0i64;v.controller().add_AcceleratorKeyPressed(&handler,&mut token)?;Ok(())
    }}
    pub fn quiet(v:&WebView)->bool {unsafe {let Ok(core)=v.webview().cast::<ICoreWebView2_8>() else{return false};let mut playing=Default::default();core.IsDocumentPlayingAudio(&mut playing).is_ok()&&!playing.as_bool()}}
    pub fn suspended(v:&WebView)->bool {unsafe {let Ok(core)=v.webview().cast::<ICoreWebView2_3>() else{return false};let mut flag=Default::default();core.IsSuspended(&mut flag).is_ok()&&flag.as_bool()}}
    pub fn suspend(v:&WebView,proxy:EventLoopProxy<Event>,id:u64,generation:u64)->bool {unsafe {let Ok(core)=v.webview().cast::<ICoreWebView2_3>() else{return false};let handler=TrySuspendCompletedHandler::create(Box::new(move |_,_|{let _=proxy.send_event(Event::SuspendDone(id,generation));Ok(())}));core.TrySuspend(&handler).is_ok()}}
    pub fn resume(v:&WebView) {unsafe {if let Ok(core)=v.webview().cast::<ICoreWebView2_3>(){let _=core.Resume();}}}
    pub fn low(v:&WebView,on:bool) {let _=v.set_memory_usage_level(if on{MemoryUsageLevel::Low}else{MemoryUsageLevel::Normal});}
}
#[cfg(windows)] pub use native::*;
#[cfg(not(windows))] pub fn install(_: &wry::WebView,_:Filter,_:crate::youtube::PlayerRequest)->Result<(), &'static str>{Err("Native blocking is Windows-only")}
#[cfg(not(windows))] pub fn mute(_: &wry::WebView,_:bool)->Result<(), &'static str>{Err("Windows only")}
#[cfg(not(windows))] pub fn watch_zoom(_: &wry::WebView,_:EventLoopProxy<Event>,_:u64,_:u64)->Result<(), &'static str>{Ok(())}
#[cfg(not(windows))] pub fn watch_downloads(_: &wry::WebView,_:EventLoopProxy<Event>,_:std::rc::Rc<std::cell::Cell<usize>>)->Result<(), &'static str>{Ok(())}
#[cfg(not(windows))] pub fn choose_download(_: &str,_:&str){}
#[cfg(not(windows))] pub fn download_action(_: &str,_:&str)->Result<(),String>{Err("Windows only".into())}
#[cfg(not(windows))] pub fn poll_downloads(_: &EventLoopProxy<Event>){}
#[cfg(not(windows))] pub fn downloads(_: &wry::WebView)->Result<(), &'static str>{Err("Windows only")}
#[cfg(not(windows))] pub fn watch_media(_: &wry::WebView,_:EventLoopProxy<Event>,_:u64,_:u64)->Result<(), &'static str>{Ok(())}
#[cfg(not(windows))] pub fn request_favicon(_: &wry::WebView,_:EventLoopProxy<Event>,_:u64,_:u64)->Result<(), &'static str>{Ok(())}
#[cfg(not(windows))] pub fn watch_navigation(_: &wry::WebView,_:EventLoopProxy<Event>,_:u64,_:u64)->Result<(), &'static str>{Ok(())}
#[cfg(not(windows))] pub fn navigation_title(_: &wry::WebView)->Option<String>{None}
#[cfg(not(windows))] pub fn watch_fullscreen(_: &wry::WebView,_:EventLoopProxy<Event>,_:u64,_:u64)->Result<(), &'static str>{Ok(())}
#[cfg(not(windows))] pub fn shortcuts(_: &wry::WebView,_:EventLoopProxy<Event>,_:u64,_:u64)->Result<(), &'static str>{Ok(())}
#[cfg(not(windows))] pub fn quiet(_: &wry::WebView)->bool{false}
#[cfg(not(windows))] pub fn suspended(_: &wry::WebView)->bool{false}
#[cfg(not(windows))] pub fn suspend(_: &wry::WebView,_:EventLoopProxy<Event>,_:u64,_:u64)->bool{false}
#[cfg(not(windows))] pub fn resume(_: &wry::WebView){}
#[cfg(not(windows))] pub fn low(_: &wry::WebView,_:bool){}
#[cfg(test)] mod tests {use super::*;#[test]fn domain_rules(){assert_eq!(classify("https://ads.doubleclick.net/foo",3),1);assert_eq!(classify("https://www.google-analytics.com/collect",3),2);assert_eq!(classify("https://doubleclick.net.evil.com/",3),0);assert_eq!(classify("https://notdoubleclick.net/",3),0);assert_eq!(classify("https://doubleclick.net/",2),0);assert_eq!(classify("https://www.youtube.com/watch?v=x",3),0);
assert_eq!(classify("https://ads.twitch.tv/ads",4),1);
assert_eq!(classify("https://aax.amazon-adsystem.com/x",4),1);
assert_eq!(classify("https://ads.twitch.tv/ads",0),0);
assert_eq!(classify("https://ads.twitch.tv.example.org/x",4),0);
assert_eq!(classify("https://usher.ttvnw.net/api/channel/hls/example.m3u8",7),0);
assert_eq!(classify("https://video-edge.example.hls.ttvnw.net/v1/segment.ts",7),0);
assert_eq!(classify("https://gql.twitch.tv/gql",7),0);}#[test]fn policy(){let c=Control::default();assert!(!c.due(Duration::from_secs(59)));assert!(c.due(Duration::from_secs(60)));assert!(c.discard_due(Duration::from_secs(10),true));assert!(!c.discard_due(Duration::from_secs(9),true));let mut disabled=c.clone();disabled.sleep_minutes=0;assert!(!disabled.discard_due(Duration::from_secs(300),true));assert!(c.low(Duration::ZERO,false));assert!(protected_site("https://discord.com/channels/1"));assert!(!protected_site("https://discord.com.example.org"));}}

// Import only unconditional hostname rules; unsupported ABP syntax is ignored.
type Domains = std::collections::HashSet<Box<str>>;
fn parse_domains(body: &str) -> Domains {
    let mut domains: Domains = body.lines().filter_map(|line| {
        let d = line.trim().strip_prefix("||")?.strip_suffix('^')?;
        if d.contains('.') && d.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') {
            Some(d.to_ascii_lowercase().into_boxed_str())
        } else {
            None
        }
    }).collect();
    domains.shrink_to_fit();
    domains
}

// Only exact host decisions are reusable. The top-level page exception and
// counters still run for every request. Never store paths or query strings.
const HOST_SLOTS: usize = 128;
struct Decision { host: Box<str>, flags: u8, kind: u8 }
struct DomainRules {
    lists: [Domains; 2],
    recent: Box<[Option<Decision>]>,
}
impl Default for DomainRules {
    fn default() -> Self {
        Self {
            lists: Default::default(),
            recent: (0..HOST_SLOTS).map(|_| None).collect(),
        }
    }
}
impl DomainRules {
    fn lookup(&self, host: &str, flags: u8) -> u8 {
        let base = classify_host(host, flags);
        if base != 0 { return base; }
        let mut h = host;
        loop {
            if flags & 1 != 0 && self.lists[0].contains(h) { return 1; }
            if flags & 2 != 0 && self.lists[1].contains(h) { return 2; }
            let Some((_, rest)) = h.split_once('.') else { return 0 };
            h = rest;
        }
    }
    fn decide(&mut self, host: &str, flags: u8) -> u8 {
        use std::hash::{Hash, Hasher};
        if host.len() > 253 { return self.lookup(host, flags); }
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        host.hash(&mut hash);
        let index = hash.finish() as usize % HOST_SLOTS;
        if let Some(hit) = &self.recent[index] {
            if hit.flags == flags && hit.host.as_ref() == host { return hit.kind; }
        }
        let kind = self.lookup(host, flags);
        self.recent[index] = Some(Decision { host: host.into(), flags, kind });
        kind
    }
}
impl Filter {
    fn replace_domains(&self, index: usize, rules: Domains) {
        // Swap and invalidate atomically. Free the old list off the request path.
        let _old = {
            let mut guard = self.lists.lock().unwrap_or_else(|e| e.into_inner());
            guard.recent.fill_with(|| None);
            std::mem::replace(&mut guard.lists[index], rules)
        };
    }
    fn classify(&self, uri: &str, flags: u8) -> u8 {
        let Ok(u) = url::Url::parse(uri) else { return 0 };
        if !matches!(u.scheme(), "http" | "https") { return 0; }
        let Some(host) = u.host_str() else { return 0 };
        self.lists.lock().unwrap_or_else(|e| e.into_inner()).decide(host.trim_end_matches('.'), flags)
    }
 pub fn refresh(&self,dir:std::path::PathBuf){let filter=self.clone();std::thread::spawn(move||{let sources=[("https://easylist.to/easylist/easylist.txt","easylist.txt"),("https://easylist.to/easylist/easyprivacy.txt","easyprivacy.txt")];let agent:ureq::Agent=ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(30))).build().into();for (i,(_,file)) in sources.iter().enumerate(){if let Ok(body)=std::fs::read_to_string(dir.join(file)){let rules=parse_domains(&body);filter.replace_domains(i,rules);}}std::thread::sleep(Duration::from_secs(2));loop{for (i,(url,file)) in sources.iter().enumerate(){if let Ok(mut response)=agent.get(*url).call(){if let Ok(body)=response.body_mut().read_to_string(){let rules=parse_domains(&body);if rules.len()>100{let _=std::fs::write(dir.join(file),body);filter.replace_domains(i,rules);}}}}std::thread::sleep(Duration::from_secs(86400));}});}
}

#[cfg(test)]
mod youtube_saver_tests {
    use super::*;
    #[test] fn legacy_defaults_and_timing() {
        let mut c:Control=serde_json::from_str("{}").unwrap();
        assert!(c.youtube_saver);assert!(!c.youtube_pause_background);c.youtube_pause_background=true;c.normalize();assert!(!c.youtube_pause_background);
        assert!(!c.youtube_due(Duration::from_secs(19),false));
        assert!(c.youtube_due(Duration::from_secs(20),false));
        assert!(c.youtube_due(Duration::from_secs(10),true));
        c.youtube_saver=false;assert!(!c.youtube_due(Duration::from_secs(100),true));
    }
    #[test] fn scope() {
        assert!(youtube_video_site("https://www.youtube.com/watch?v=x"));
        assert!(!youtube_video_site("https://music.youtube.com/watch?v=x"));
        assert!(!youtube_video_site("https://youtube.com.evil.example/"));
        assert!(protected_site("https://music.youtube.com/"));
    }
}

#[cfg(test)]mod ultra_tests{use super::*;#[test]fn ultra_is_opt_in_and_never_resets_never_sleep(){let mut c=Control::default();assert!(!c.ultra);assert!(!c.discard_due(Duration::from_secs(20),false));c.ultra=true;assert!(c.discard_due(Duration::from_secs(20),false));c.sleep_minutes=0;assert!(!c.discard_due(Duration::from_secs(500),true));assert!(!c.youtube_due(Duration::from_secs(500),true));}}

#[cfg(not(windows))]
pub fn capture_page(_: &wry::WebView,done:impl FnOnce(Result<Vec<u8>,String>)+'static)->Result<(), &'static str>{done(Err("Page capture is available on Windows.".into()));Ok(())}



#[cfg(test)]
mod youtube_filter_tests {
    use super::*;
    #[test]
    fn exception_is_automatic_and_site_scoped() {
        let mut c:Control=serde_json::from_str("{}").unwrap();
        assert!(c.youtube_allow_ads);
        assert!(c.youtube_acceleration() && !c.youtube_cosmetic());
        let yt="https://www.youtube.com/watch?v=x";
        assert_eq!(request_flags(c.flags(),yt),0);
        c.youtube_allow_ads=true;
        assert!(c.youtube_acceleration() && !c.youtube_cosmetic());
        assert!(c.ads && c.trackers && c.twitch_ads && c.youtube_ads);
        for page in [yt,"https://music.youtube.com/","https://youtu.be/x","https://www.youtube-nocookie.com/embed/x"] {
            let flags=request_flags(c.flags(),page);
            assert_eq!(flags,0);
            assert_eq!(classify("https://ads.doubleclick.net/ad",flags),0);
        }
        for page in ["https://youtube.com.evil.test/","https://evil.test/?youtube.com","https://twitch.tv/","about:blank","file:///youtube.com"] {
            assert_eq!(request_flags(c.flags(),page),7);
            assert_eq!(classify("https://ads.doubleclick.net/ad",request_flags(c.flags(),page)),1);
        }
        c.youtube_allow_ads=false;
        assert!(c.youtube_acceleration() && !c.youtube_cosmetic());
        assert_eq!(classify("https://ads.doubleclick.net/ad",request_flags(c.flags(),yt)),0);
        c.youtube_ads=false; assert!(!c.youtube_acceleration() && c.youtube_skip);
    }
}

#[cfg(test)]
mod filter_cache_tests {
    use super::*;

    #[test]
    fn cached_decisions_respect_flags_refresh_and_hostname_boundaries() {
        let filter = Filter::default();
        let url = "https://cdn.example.org/a?private=1";
        assert_eq!(filter.classify(url, 3), 0);
        filter.replace_domains(1, parse_domains("||example.org^"));
        assert_eq!(filter.classify(url, 3), 2);
        assert_eq!(filter.classify("https://CDN.EXAMPLE.ORG./other", 3), 2);
        assert_eq!(filter.classify(url, 1), 0);
        filter.replace_domains(0, parse_domains("||cdn.example.org^"));
        assert_eq!(filter.classify(url, 3), 1);
        assert_eq!(filter.classify(url, 2), 2);
        assert_eq!(filter.classify("https://notexample.org/", 3), 0);
        assert_eq!(filter.classify("https://example.org.invalid/", 3), 0);
        filter.replace_domains(0, Domains::new());
        assert_eq!(filter.classify(url, 3), 2);
        filter.replace_domains(1, Domains::new());
        assert_eq!(filter.classify(url, 3), 0);
    }

    #[test]
    fn collisions_only_evict_and_never_change_a_decision() {
        let mut rules = DomainRules::default();
        for i in 0..HOST_SLOTS * 8 {
            for host in [format!("{i}.doubleclick.net"), format!("{i}.example.net")] {
                for flags in [7, 2, 1, 0] {
                    let expected = rules.lookup(&host, flags);
                    assert_eq!(rules.decide(&host, flags), expected);
                    assert_eq!(rules.decide(&host, flags), expected);
                }
            }
        }
        assert_eq!(rules.recent.len(), HOST_SLOTS);
    }
}

#[cfg(test)]
mod privacy_controls {
    use super::*;
    #[test]
    fn existing_profiles_keep_site_choices_and_updates_reach_open_views() {
        let mut c:Control=serde_json::from_str(r#"{"ads":false}"#).unwrap();
        let base=c.flags();
        let shared=Filter::default();
        let view=shared.clone();
        assert_eq!(c.permission_mask(),0);
        c.block_camera=true;c.block_location=true;
        shared.configure(&c);
        assert_eq!(view.permissions.load(Ordering::Relaxed),CAMERA|LOCATION);
        assert_eq!(c.flags(),base);
        c.block_notifications=true;c.block_microphone=true;
        let restored:Control=serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(restored.permission_mask(),15);
        shared.configure(&Control::default());
        assert_eq!(view.permissions.load(Ordering::Relaxed),0);
    }
}
