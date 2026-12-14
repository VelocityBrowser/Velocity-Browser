#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod engine;
use eframe::egui::{self,Color32,FontId,Align2,Pos2,Rect,Sense,Vec2};
use std::{io::Read,sync::mpsc::{self,Receiver},time::Duration};
use url::Url;
const HOME:&str=r#"<!doctype html><html><head><title>Velocity Engine</title><style>body{background:#f2f3f7;color:#20212b;padding:28px} .card{background:white;padding:22px;margin:12px} h1{color:#c21d48;font-size:38px} a{color:#a51c42} .small{font-size:14px;color:#666666}</style></head><body><h1>Velocity Engine</h1><p>Independent engine · developer preview 0.0.1</p><div class="card"><h2>Welcome to your own browser engine.</h2><p>This page is parsed, styled and laid out by Velocity code, not Servo or Chromium.</p><p><a href="https://example.com/">Example Domain</a></p><p><a href="https://info.cern.ch/">The first website</a></p><p><a href="https://www.w3.org/">W3C</a></p></div><div class="card"><h2>Rendering test</h2><p style="color:#a51c42;font-size:22px">CSS colour, font sizing and custom block layout.</p><p>Links, wrapping, backgrounds, padding, tabs and history are enabled.</p><p class="small">No JavaScript, cookies, images, video, forms or complete HTML/CSS compatibility yet.</p></div></body></html>"#;
struct Document {url:String,title:String,root:engine::Node,rules:Vec<engine::Rule>}
impl Document {
    fn new(url:String,html:&str)->Self{
        let root=engine::parse_html(html);let title=engine::title(&root).filter(|t|!t.trim().is_empty()).unwrap_or_else(||url.clone());let rules=engine::styles(&root);Self{url,title,root,rules}
    }
}
fn allowed(u:&Url)->bool{matches!(u.scheme(),"http"|"https") && u.host_str().is_some() && u.username().is_empty() && u.password().is_none()}
fn fetch(url:&str)->Result<Document,String>{
    let u=Url::parse(url).map_err(|e|e.to_string())?;if !allowed(&u){return Err("Only HTTP and HTTPS pages without embedded credentials are supported.".into());}
    let client=reqwest::blocking::Client::builder().timeout(Duration::from_secs(20)).connect_timeout(Duration::from_secs(8)).user_agent("VelocityEngine/0.0.1 (experimental)").redirect(reqwest::redirect::Policy::custom(|a|{
        if a.previous().len()>=8 || !allowed(a.url()){a.stop()}else{a.follow()}
    })).build().map_err(|e|e.to_string())?;
    let response=client.get(u).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?;
    let final_url=response.url().to_string();
    let mime=response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v|v.to_str().ok()).unwrap_or("text/html").to_ascii_lowercase();
    if !mime.starts_with("text/html")&&!mime.starts_with("text/plain")&&!mime.starts_with("application/xhtml+xml"){return Err(format!("Unsupported content type: {}",mime));}
    let mut data=vec![];response.take(2_000_001).read_to_end(&mut data).map_err(|e|e.to_string())?;
    if data.len()>2_000_000{return Err("Page exceeds the prototype's 2 MB limit.".into());}
    let html=String::from_utf8_lossy(&data);
    if mime.starts_with("text/plain"){
        let escaped=html.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;");
        Ok(Document::new(final_url,&format!("<body><p>{}</p></body>",escaped)))
    }else{Ok(Document::new(final_url,&html))}
}
struct Tab {address:String,doc:Document,history:Vec<String>,index:usize,pending:Option<Receiver<Result<Document,String>>>,error:Option<String>,scroll_epoch:u64}
impl Tab {
    fn new()->Self{Self{address:"velocity://home".into(),doc:Document::new("velocity://home".into(),HOME),history:vec!["velocity://home".into()],index:0,pending:None,error:None,scroll_epoch:0}}
    fn load(&mut self,url:String){
        self.address=url.clone();self.error=None;self.pending=None;self.scroll_epoch+=1;
        if url=="velocity://home"{self.doc=Document::new(url,HOME);return;}
        let (tx,rx)=mpsc::channel();self.pending=Some(rx);
        std::thread::spawn(move||{let _=tx.send(fetch(&url));});
    }
    fn navigate(&mut self,url:String){self.history.truncate(self.index+1);self.history.push(url.clone());self.index=self.history.len()-1;self.load(url);}
    fn back(&mut self){if self.index>0{self.index-=1;self.load(self.history[self.index].clone());}}
    fn forward(&mut self){if self.index+1<self.history.len(){self.index+=1;self.load(self.history[self.index].clone());}}
    fn poll(&mut self){
        let result=self.pending.as_ref().map(|rx|rx.try_recv());
        match result{Some(Ok(Ok(doc)))=>{self.address=doc.url.clone();self.history[self.index]=doc.url.clone();self.doc=doc;self.pending=None;},Some(Ok(Err(e)))=>{self.error=Some(e);self.pending=None;},Some(Err(mpsc::TryRecvError::Disconnected))=>{self.error=Some("Network worker stopped.".into());self.pending=None;},_=>{}}
    }
}
fn normalize(s:&str)->String{
    let s=s.trim();if s=="velocity://home"||s.contains("://"){return s.into();}
    if s.contains('.')&&!s.contains(char::is_whitespace){return format!("https://{}",s);}
    let mut u=Url::parse("https://www.google.com/search").unwrap();u.query_pairs_mut().append_pair("q",s);u.to_string()
}
struct Browser{tabs:Vec<Tab>,active:usize}
impl Browser{fn new()->Self{Self{tabs:vec![Tab::new()],active:0}}}
fn rgba(c:engine::Color)->Color32{Color32::from_rgba_unmultiplied(c[0],c[1],c[2],c[3])}
impl eframe::App for Browser{
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        for t in &mut self.tabs{t.poll();}
        if self.tabs.iter().any(|t|t.pending.is_some()){ctx.request_repaint_after(Duration::from_millis(100));}
        egui::TopBottomPanel::top("chrome").show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.heading(egui::RichText::new("VELOCITY").color(Color32::from_rgb(231,45,91)));
                let mut close=None;
                for (i,t) in self.tabs.iter().enumerate(){let mut name:String=t.doc.title.chars().take(22).collect();if t.pending.is_some(){name="Loading…".into();}
                    if ui.selectable_label(self.active==i,name).clicked(){self.active=i;}
                    if self.tabs.len()>1&&ui.small_button("×").clicked(){close=Some(i);}
                }
                if let Some(i)=close{self.tabs.remove(i);if self.active>=i{self.active=self.active.saturating_sub(1);}}
                if ui.button("+").clicked()&&self.tabs.len()<12{self.tabs.push(Tab::new());self.active=self.tabs.len()-1;}
            });
            ui.separator();
            let tab=&mut self.tabs[self.active];
            ui.horizontal(|ui|{
                if ui.add_enabled(tab.index>0,egui::Button::new("←")).clicked(){tab.back();}
                if ui.add_enabled(tab.index+1<tab.history.len(),egui::Button::new("→")).clicked(){tab.forward();}
                if ui.button("↻").clicked(){tab.load(tab.history[tab.index].clone());}
                if ui.button("Home").clicked(){tab.navigate("velocity://home".into());}
                let field=ui.add_sized([ (ui.available_width()-52.).max(80.),24.],egui::TextEdit::singleline(&mut tab.address).hint_text("Enter URL or search"));
                let enter=field.lost_focus()&&ui.input(|i|i.key_pressed(egui::Key::Enter));
                if ui.button("Go").clicked()||enter{tab.navigate(normalize(&tab.address));}
            });
        });
        let tab=&mut self.tabs[self.active];
        egui::TopBottomPanel::bottom("status").show(ctx,|ui|{ui.horizontal(|ui|{ui.label("Velocity Native Engine 0.0.1");ui.separator();ui.label(if tab.pending.is_some(){"Loading"}else{"Preview · HTML/CSS only"});});});
        let mut link=None;
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::WHITE)).show(ctx,|ui|{
            if let Some(e)=&tab.error{ui.colored_label(Color32::from_rgb(170,20,40),format!("Navigation failed: {}",e));return;}
            egui::ScrollArea::vertical().id_salt(("page",self.active,tab.scroll_epoch)).show(ui,|ui|{
                let width=ui.available_width().max(100.);let painter=ui.painter().clone();
                let page=engine::layout(&tab.doc.root,&tab.doc.rules,width,|s,size|painter.layout_no_wrap(s.to_owned(),FontId::proportional(size),Color32::BLACK).size().x);
                let (rect,response)=ui.allocate_exact_size(Vec2::new(width,page.height.max(ui.available_height()).max(1.)),Sense::click());
                let p=ui.painter_at(rect);let clicked=if response.clicked(){response.interact_pointer_pos()}else{None};let hover=response.hover_pos();
                for command in page.commands{
                    match command{
                        engine::Paint::Rect{x,y,w,h,color}=>{let r=Rect::from_min_size(rect.min+Vec2::new(x,y),Vec2::new(w,h));if p.clip_rect().intersects(r){p.rect_filled(r,0.,rgba(color));}},
                        engine::Paint::Text{x,y,w,h,size,color,text,link:href}=>{
                            let pos=rect.min+Vec2::new(x,y);let r=Rect::from_min_size(pos,Vec2::new(w,h));if !p.clip_rect().intersects(r){continue;}
                            p.text(pos,Align2::LEFT_TOP,text,FontId::proportional(size),rgba(color));
                            if let Some(href)=href{
                                let line_y=pos.y+size+1.;p.line_segment([Pos2::new(pos.x,line_y),Pos2::new(pos.x+w,line_y)],egui::Stroke::new(1.,rgba(color)));
                                if hover.is_some_and(|pt|r.contains(pt)){ctx.set_cursor_icon(egui::CursorIcon::PointingHand);}
                                if clicked.is_some_and(|pt|r.contains(pt)){link=Some(href);}
                            }
                        }
                    }
                }
            });
        });
        if let Some(href)=link{
            let resolved=Url::parse(&tab.doc.url).and_then(|u|u.join(&href)).or_else(|_|Url::parse(&href));
            if let Ok(u)=resolved{if allowed(&u){tab.navigate(u.to_string());}}
        }
    }
}
fn main()->eframe::Result<()>{
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1180.,780.]).with_min_inner_size([700.,450.]),..Default::default()};
    eframe::run_native("Velocity Engine Experimental",options,Box::new(|cc|{cc.egui_ctx.set_visuals(egui::Visuals::dark());Ok(Box::new(Browser::new()))}))
}
