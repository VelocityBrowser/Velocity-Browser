//! Experimental native browser shell. Not included in the production executable.
//! cargo run --example native_shell --features native-shell-prototype
#[cfg(not(windows))]
fn main(){ eprintln!("The native shell prototype is Windows-only."); }

#[cfg(windows)]
mod native {
    use std::{ffi::c_void, path::PathBuf, ptr::null_mut};
    use winit::{application::ApplicationHandler, dpi::{LogicalSize,PhysicalPosition,PhysicalSize}, event::WindowEvent, event_loop::{ActiveEventLoop,ControlFlow,EventLoop,EventLoopProxy}, window::{Window,WindowId}};
    use wry::{WebContext,WebView,WebViewBuilder,Rect,PageLoadEvent,NewWindowResponse,raw_window_handle::{HasWindowHandle,RawWindowHandle}};
    type Hwnd=*mut c_void;
    type Subclass=unsafe extern "system" fn(Hwnd,u32,usize,isize,usize,usize)->isize;
    #[link(name="user32")]
    unsafe extern "system" {
        fn CreateWindowExW(ex:u32,class:*const u16,name:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:Hwnd,menu:*mut c_void,instance:*mut c_void,param:*mut c_void)->Hwnd;
        fn MoveWindow(hwnd:Hwnd,x:i32,y:i32,w:i32,h:i32,repaint:i32)->i32;
        fn SetWindowTextW(hwnd:Hwnd,text:*const u16)->i32;
        fn GetWindowTextW(hwnd:Hwnd,text:*mut u16,max:i32)->i32;
        fn SendMessageW(hwnd:Hwnd,msg:u32,w:usize,l:isize)->isize;
    }
    #[link(name="comctl32")]
    unsafe extern "system" {
        fn SetWindowSubclass(hwnd:Hwnd,callback:Subclass,id:usize,data:usize)->i32;
        fn RemoveWindowSubclass(hwnd:Hwnd,callback:Subclass,id:usize)->i32;
        fn DefSubclassProc(hwnd:Hwnd,msg:u32,w:usize,l:isize)->isize;
    }
    const BACK:u16=101;const FORWARD:u16=102;const RELOAD:u16=103;
    const NEW:u16=104;const CLOSE:u16=105;const TABS:u16=106;const GO:u16=107;
    const CB_ADDSTRING:u32=0x143;const CB_GETCURSEL:u32=0x147;const CB_RESETCONTENT:u32=0x14b;const CB_SETCURSEL:u32=0x14e;
    fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(std::iter::once(0)).collect()}
    fn text(h:Hwnd,s:&str){unsafe{SetWindowTextW(h,wide(s).as_ptr());}}
    fn read(h:Hwnd)->String{let mut b=vec![0u16;16385];let n=unsafe{GetWindowTextW(h,b.as_mut_ptr(),b.len() as i32)}.max(0) as usize;String::from_utf16_lossy(&b[..n])}
    fn allowed(s:&str)->bool{url::Url::parse(s).is_ok_and(|u|matches!(u.scheme(),"http"|"https")&&u.host_str().is_some()&&u.username().is_empty()&&u.password().is_none())}
    fn target(s:&str)->Option<String>{
        let s=s.trim();if s.is_empty(){return None;}if allowed(s){return Some(s.into());}
        if s.contains("://"){return None;}
        if s.contains('.')&&!s.chars().any(char::is_whitespace){let u=format!("https://{s}");if allowed(&u){return Some(u);}}
        let mut u=url::Url::parse("https://www.google.com/search").ok()?;u.query_pairs_mut().append_pair("q",s);Some(u.to_string())
    }
    #[derive(Debug)]enum Event{Click(u16),Loaded(u64,String),Title(u64,String)}
    unsafe extern "system" fn parent_proc(hwnd:Hwnd,msg:u32,w:usize,l:isize,_id:usize,data:usize)->isize{
        if msg==0x111 && data!=0{
            let id=(w&0xffff) as u16;let notice=(w>>16)&0xffff;
            if (id==TABS&&notice==1)||(matches!(id,BACK|FORWARD|RELOAD|NEW|CLOSE|GO)&&notice==0){
                let proxy=unsafe{&*(data as *const EventLoopProxy<Event>)};
                let _=proxy.send_event(Event::Click(id));
                return 0;
            }
        }
        unsafe{DefSubclassProc(hwnd,msg,w,l)}
    }
    fn child(parent:Hwnd,class:&str,label:&str,style:u32,id:u16)->Hwnd{
        unsafe{CreateWindowExW(0,wide(class).as_ptr(),wide(label).as_ptr(),0x40000000|0x10000000|style,0,0,1,1,parent,id as usize as *mut c_void,null_mut(),null_mut())}
    }
    struct Controls{parent:Hwnd,buttons:[Hwnd;5],tabs:Hwnd,address:Hwnd,go:Hwnd,home:Hwnd}
    impl Controls{
        fn new(parent:Hwnd)->Option<Self>{
            let buttons=[(BACK,"Back"),(FORWARD,"Forward"),(RELOAD,"Reload"),(NEW,"New tab"),(CLOSE,"Close tab")].map(|(id,label)|child(parent,"BUTTON",label,0x10000,id));
            let tabs=child(parent,"COMBOBOX","",0x10000|0x200000|3,TABS);
            let address=child(parent,"EDIT","",0x10000|0x800000|0x80,108);
            let go=child(parent,"BUTTON","Go",0x10000,GO);
            let home=child(parent,"STATIC","Velocity native shell preview — enter an address above.",0,109);
            if buttons.iter().any(|h|h.is_null())||[tabs,address,go,home].iter().any(|h|h.is_null()){return None;}
            Some(Self{parent,buttons,tabs,address,go,home})
        }
        fn layout(&self,width:u32,height:u32,scale:f64){
            let px=|n:f64|(n*scale).round() as i32;
            let w=width as i32;let h=height as i32;
            unsafe{
                for (i,b) in self.buttons.iter().enumerate(){MoveWindow(*b,px(5.+i as f64*74.),px(4.),px(70.),px(28.),1);}
                MoveWindow(self.tabs,px(377.),px(4.),(w-px(382.)).max(40),px(180.),1);
                MoveWindow(self.address,px(5.),px(37.),(w-px(80.)).max(1),px(29.),1);
                MoveWindow(self.go,(w-px(70.)).max(0),px(37.),px(65.),px(29.),1);
                MoveWindow(self.home,px(24.),px(110.),(w-px(48.)).max(1),(h-px(115.)).max(1),1);
            }
        }
    }
    struct Tab{id:u64,url:String,title:String,view:Option<WebView>}
    impl Tab{fn new(id:u64)->Self{Self{id,url:String::new(),title:"New tab".into(),view:None}}}
    struct App {
        tabs:Vec<Tab>, context:WebContext, controls:Option<Controls>, window:Option<Window>,
        proxy:Box<EventLoopProxy<Event>>, active:usize,next:u64,subclassed:bool
    }
    impl App {
        fn bounds(&self)->Rect{
            let w=self.window.as_ref().unwrap();let size=w.inner_size();let top=(72.*w.scale_factor()).round() as u32;
            Rect{position:PhysicalPosition::new(0,top as i32).into(),size:PhysicalSize::new(size.width.max(1),size.height.saturating_sub(top).max(1)).into()}
        }
        fn sync(&self){
            let Some(c)=&self.controls else{return;};
            unsafe{
                SendMessageW(c.tabs,CB_RESETCONTENT,0,0);
                for t in &self.tabs{SendMessageW(c.tabs,CB_ADDSTRING,0,wide(&t.title).as_ptr() as isize);}
                SendMessageW(c.tabs,CB_SETCURSEL,self.active,0);
            }
            text(c.address,&self.tabs[self.active].url);
            for (i,t) in self.tabs.iter().enumerate(){if let Some(v)=&t.view{let _=v.set_visible(i==self.active);}}
        }
        fn resize(&self){
            let(Some(w),Some(c))=(&self.window,&self.controls)else{return;};let size=w.inner_size();
            c.layout(size.width,size.height,w.scale_factor());let bounds=self.bounds();
            for t in &self.tabs{if let Some(v)=&t.view{let _=v.set_bounds(bounds);}}
        }
        fn add(&mut self){if self.tabs.len()>=100{return;}let id=self.next;self.next+=1;self.tabs.push(Tab::new(id));self.active=self.tabs.len()-1;self.sync();}
        fn open(&mut self){
            let Some(c)=&self.controls else{return;};let Some(url)=target(&read(c.address))else{return;};
            let i=self.active;
            if let Some(v)=&self.tabs[i].view{if v.load_url(&url).is_err(){return;}}
            else{
                let id=self.tabs[i].id;let p=(*self.proxy).clone();let q=p.clone();let bounds=self.bounds();
                let result=WebViewBuilder::new_with_web_context(&mut self.context)
                    .with_url(&url).with_bounds(bounds).with_navigation_handler(|u|allowed(&u)||u=="about:blank")
                    .with_new_window_req_handler(|_,_|NewWindowResponse::Deny)
                    .with_document_title_changed_handler(move|title|{let _=q.send_event(Event::Title(id,title));})
                    .with_on_page_load_handler(move|event,url|{if matches!(event,PageLoadEvent::Finished){let _=p.send_event(Event::Loaded(id,url));}})
                    .build_as_child(self.window.as_ref().unwrap());
                match result{Ok(v)=>self.tabs[i].view=Some(v),Err(e)=>{text(c.home,&format!("Could not start website renderer: {e}"));return;}}
            }
            self.tabs[i].url=url.clone();self.tabs[i].title=url;self.sync();
        }
        fn unhook(&mut self){if self.subclassed{if let Some(c)=&self.controls{unsafe{RemoveWindowSubclass(c.parent,parent_proc,1);}}self.subclassed=false;}}
    }
    impl Drop for App{fn drop(&mut self){self.unhook();}}
    impl ApplicationHandler<Event> for App {
        fn resumed(&mut self,el:&ActiveEventLoop){
            if self.window.is_some(){return;}
            let w=match el.create_window(Window::default_attributes().with_title("Velocity — native shell experiment").with_inner_size(LogicalSize::new(1100.,760.)).with_min_inner_size(LogicalSize::new(700.,400.))){Ok(w)=>w,Err(e)=>{eprintln!("{e}");el.exit();return;}};
            let hwnd=match w.window_handle().map(|h|h.as_raw()){Ok(RawWindowHandle::Win32(h))=>h.hwnd.get() as Hwnd,_=>{el.exit();return;}};
            let Some(c)=Controls::new(hwnd)else{el.exit();return;};
            if unsafe{SetWindowSubclass(hwnd,parent_proc,1,(&*self.proxy as *const EventLoopProxy<Event>) as usize)}==0{el.exit();return;}
            self.subclassed=true;self.controls=Some(c);self.window=Some(w);self.add();self.resize();
        }
        fn window_event(&mut self,el:&ActiveEventLoop,_:WindowId,event:WindowEvent){match event{WindowEvent::CloseRequested=>{self.unhook();self.tabs.clear();el.exit();},WindowEvent::Resized(_)|WindowEvent::ScaleFactorChanged{..}=>self.resize(),_=>{}}}
        fn user_event(&mut self,_:&ActiveEventLoop,event:Event){
            if self.tabs.is_empty(){return;}
            match event{
                Event::Click(NEW)=>self.add(),
                Event::Click(CLOSE)=>{self.tabs.remove(self.active);if self.tabs.is_empty(){self.add();}else{self.active=self.active.min(self.tabs.len()-1);self.sync();}},
                Event::Click(TABS)=>{if let Some(c)=&self.controls{let i=unsafe{SendMessageW(c.tabs,CB_GETCURSEL,0,0)};if i>=0&&(i as usize)<self.tabs.len(){self.active=i as usize;self.sync();}}},
                Event::Click(GO)=>self.open(),
                Event::Click(key)=>{if let Some(v)=&self.tabs[self.active].view{match key{BACK=>{let _=v.go_back();},FORWARD=>{let _=v.go_forward();},RELOAD=>{let _=v.reload();},_=>{}}}},
                Event::Loaded(id,url)=>{if allowed(&url){if let Some(t)=self.tabs.iter_mut().find(|t|t.id==id){t.url=url;self.sync();}}},
                Event::Title(id,title)=>{if !title.trim().is_empty(){if let Some(t)=self.tabs.iter_mut().find(|t|t.id==id){t.title=title.chars().take(150).collect();self.sync();}}}
            }
        }
    }
    pub fn run(){
        let profile=std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("VelocityNativePrototype").join(uuid::Uuid::new_v4().to_string());
        let _=std::fs::create_dir_all(&profile);
        let el=EventLoop::<Event>::with_user_event().build().expect("event loop");el.set_control_flow(ControlFlow::Wait);
        let mut app=App{tabs:vec![],context:WebContext::new(Some(profile)),controls:None,window:None,proxy:Box::new(el.create_proxy()),active:0,next:1,subclassed:false};
        el.run_app(&mut app).expect("native shell loop");
    }
}
#[cfg(windows)]fn main(){native::run();}
