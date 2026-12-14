#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod engine;
mod resources;
use eframe::egui::{self,Color32,FontId,Align2,Pos2,Rect,Sense,Vec2};
use std::{collections::BTreeMap,io::Read,sync::mpsc::{self,Receiver},time::Duration};
use url::Url;
const HOME:&str=r#"<!doctype html><html><head><title>New tab</title><style>body{background:#12141b;color:#e7e9f2;padding:32px;margin:0;font-size:17px;line-height:1.6}h1{color:#fa416c;font-size:46px;margin:12px}h2{font-size:23px;color:#f2f3fa}a{color:#ff7798}.hero{background:#1c202b;padding:32px;border-radius:18px;margin:12px}.tiles{display:grid;grid-template-columns:repeat(3,1fr);gap:14px;margin:12px}.tile{background:#212633;padding:20px;border-radius:12px;min-height:104px}.note{color:#a2a8b9;font-size:14px}</style></head><body><div class="hero"><h1>VELOCITY</h1><p>Your independent web engine. No Chromium. No Servo.</p><p class="note">Native Engine · developer preview 0.0.5</p></div><h2>Quick access</h2><div class="tiles"><div class="tile"><a href="https://example.com/">Example Domain</a><p>Simple HTML test</p></div><div class="tile"><a href="http://info.cern.ch/">CERN</a><p>The first website</p></div><div class="tile"><a href="https://en.wikipedia.org/wiki/Main_Page">Wikipedia</a><p>Styles and images</p></div><div class="tile"><a href="https://www.w3.org/">W3C</a><p>Web standards</p></div><div class="tile"><a href="https://duckduckgo.com/html/">DuckDuckGo</a><p>Basic HTML search</p></div><div class="tile"><a href="https://news.ycombinator.com/">Hacker News</a><p>Text and links</p></div></div><p class="note">Preview: partial CSS grid and flex, external CSS and image decoding. JavaScript and video are not supported.</p></body></html>"#;
struct Document {url:String,title:String,root:engine::Node,rules:Vec<engine::Rule>,images:BTreeMap<String,egui::ColorImage>,dimensions:BTreeMap<String,(u32,u32)>}
impl Document {
    fn new(url:String,html:&str)->Self{
        let root=engine::parse_html(html);let title=engine::title(&root).filter(|t|!t.trim().is_empty()).unwrap_or_else(||url.clone());let rules=engine::styles(&root);Self{url,title,root,rules,images:BTreeMap::new(),dimensions:BTreeMap::new()}
    }
}
fn allowed(u:&Url)->bool{matches!(u.scheme(),"http"|"https") && u.host_str().is_some() && u.username().is_empty() && u.password().is_none()}
fn network_error(error:reqwest::Error)->String{
    use std::error::Error;
    let mut details=error.to_string();
    let mut cause=error.source();
    while let Some(e)=cause{details.push_str("\n");details.push_str(&e.to_string());cause=e.source();}
    details
}
fn fetch(url:&str)->Result<Document,String>{
    let u=Url::parse(url).map_err(|e|e.to_string())?;if !allowed(&u){return Err("Only HTTP and HTTPS pages without embedded credentials are supported.".into());}
    let client=reqwest::blocking::Client::builder().timeout(Duration::from_secs(20)).connect_timeout(Duration::from_secs(8)).user_agent("VelocityEngine/0.0.5 (experimental)").redirect(reqwest::redirect::Policy::custom(|a|{
        if a.previous().len()>=8 || !allowed(a.url()){a.stop()}else{a.follow()}
    })).build().map_err(|e|e.to_string())?;
    let response=client.get(u).header(reqwest::header::ACCEPT,"text/html,application/xhtml+xml,text/plain;q=0.9,*/*;q=0.5").send().map_err(network_error)?.error_for_status().map_err(network_error)?;
    let final_url=response.url().to_string();
    let mime=response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v|v.to_str().ok()).unwrap_or("text/html").to_ascii_lowercase();
    if !mime.starts_with("text/html")&&!mime.starts_with("text/plain")&&!mime.starts_with("application/xhtml+xml"){return Err(format!("Unsupported content type: {}",mime));}
    let mut data=vec![];response.take(2_000_001).read_to_end(&mut data).map_err(|e|e.to_string())?;
    if data.len()>2_000_000{return Err("Page exceeds the prototype's 2 MB limit.".into());}
    let html=String::from_utf8_lossy(&data);
    if mime.starts_with("text/plain"){
        let escaped=html.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;");
        Ok(Document::new(final_url,&format!("<body><p>{}</p></body>",escaped)))
    }else{
        let mut doc=Document::new(final_url,&html);
        let base=Url::parse(&doc.url).map_err(|e|e.to_string())?;
        let (css,images)=resources::load(&client,&base,&doc.root);
        doc.rules=engine::combined_styles(&doc.root,&css);
        doc.dimensions=images.iter().map(|(k,v)|(k.clone(),(v.size[0] as u32,v.size[1] as u32))).collect();
        doc.images=images;
        Ok(doc)
    }
}
struct Tab {address:String,doc:Document,history:Vec<String>,index:usize,pending:Option<Receiver<Result<Document,String>>>,error:Option<String>,scroll_epoch:u64,textures:BTreeMap<String,egui::TextureHandle>,cached:Option<(f32,f32,engine::Page)>}
impl Tab {
    fn new()->Self{Self{address:"velocity://home".into(),doc:Document::new("velocity://home".into(),HOME),history:vec!["velocity://home".into()],index:0,pending:None,error:None,scroll_epoch:0,textures:BTreeMap::new(),cached:None}}
    fn load(&mut self,url:String){
        self.address=url.clone();self.error=None;self.pending=None;self.scroll_epoch+=1;self.textures.clear();self.cached=None;
        if url=="velocity://home"{self.doc=Document::new(url,HOME);return;}
        let (tx,rx)=mpsc::channel();self.pending=Some(rx);
        std::thread::spawn(move||{let _=tx.send(fetch(&url));});
    }
    fn navigate(&mut self,url:String){self.history.truncate(self.index+1);self.history.push(url.clone());self.index=self.history.len()-1;self.load(url);}
    fn back(&mut self){if self.index>0{self.index-=1;self.load(self.history[self.index].clone());}}
    fn forward(&mut self){if self.index+1<self.history.len(){self.index+=1;self.load(self.history[self.index].clone());}}
    fn poll(&mut self){
        let result=self.pending.as_ref().map(|rx|rx.try_recv());
        match result{Some(Ok(Ok(doc)))=>{self.address=doc.url.clone();self.history[self.index]=doc.url.clone();self.doc=doc;self.textures.clear();self.cached=None;self.pending=None;},Some(Ok(Err(e)))=>{self.error=Some(e);self.pending=None;},Some(Err(mpsc::TryRecvError::Disconnected))=>{self.error=Some("Network worker stopped.".into());self.pending=None;},_=>{}}
    }
}
fn normalize(s:&str)->String{
    let s=s.trim();if s=="velocity://home"||s.contains("://"){return s.into();}
    if s.contains('.')&&!s.contains(char::is_whitespace){return format!("https://{}",s);}
    let mut u=Url::parse("https://duckduckgo.com/html/").unwrap();u.query_pairs_mut().append_pair("q",s);u.to_string()
}
struct Browser{tabs:Vec<Tab>,active:usize,search:String,logo:Option<egui::TextureHandle>}
impl Browser{fn new()->Self{Self{tabs:vec![Tab::new()],active:0,search:String::new(),logo:None}}}
fn rgba(c:engine::Color)->Color32{Color32::from_rgba_unmultiplied(c[0],c[1],c[2],c[3])}
impl eframe::App for Browser{
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        for t in &mut self.tabs{t.poll();}
        if self.tabs.iter().any(|t|t.pending.is_some()){ctx.request_repaint_after(Duration::from_millis(100));}
        egui::TopBottomPanel::top("chrome").frame(egui::Frame::default().fill(Color32::from_rgb(20,22,29)).inner_margin(8)).show(ctx,|ui|{
            ui.horizontal(|ui|{
                if self.logo.is_none(){if let Some(img)=resources::icon(){self.logo=Some(ctx.load_texture("velocity-logo",img,egui::TextureOptions::LINEAR));}}
                if let Some(logo)=&self.logo{ui.image((logo.id(),Vec2::splat(26.)));}
                ui.label(egui::RichText::new("VELOCITY").size(18.).strong().color(Color32::from_rgb(244,55,100)));
                let mut close=None;
                for (i,t) in self.tabs.iter().enumerate(){let mut name:String=t.doc.title.chars().take(22).collect();if t.pending.is_some(){name="Loading…".into();}
                    if ui.add(egui::Button::new(name).selected(self.active==i).min_size(Vec2::new(120.,30.))).clicked(){self.active=i;}
                    if self.tabs.len()>1&&ui.small_button("×").clicked(){close=Some(i);}
                }
                if let Some(i)=close{self.tabs.remove(i);if self.active>=i{self.active=self.active.saturating_sub(1);}}
                if ui.button("+").clicked()&&self.tabs.len()<12{self.tabs.push(Tab::new());self.active=self.tabs.len()-1;}
            });
            ui.separator();
            let tab=&mut self.tabs[self.active];
            ui.horizontal(|ui|{
                if ui.add_enabled(tab.index>0,egui::Button::new("Back")).clicked(){tab.back();}
                if ui.add_enabled(tab.index+1<tab.history.len(),egui::Button::new("Forward")).clicked(){tab.forward();}
                if ui.button("Reload").clicked(){tab.load(tab.history[tab.index].clone());}
                if ui.button("Home").clicked(){tab.navigate("velocity://home".into());}
                let field=ui.add_sized([ (ui.available_width()-64.).max(80.),32.],egui::TextEdit::singleline(&mut tab.address).hint_text("Enter URL or search"));
                let enter=field.lost_focus()&&ui.input(|i|i.key_pressed(egui::Key::Enter));
                if ui.button("Go").clicked()||enter{tab.navigate(normalize(&tab.address));}
            });
        });
        let tab=&mut self.tabs[self.active];
        if tab.doc.url=="velocity://home" && tab.pending.is_none() && tab.error.is_none(){
            egui::TopBottomPanel::top("home-search").frame(egui::Frame::default().fill(Color32::from_rgb(18,20,27)).inner_margin(18)).show(ctx,|ui|{
                ui.horizontal(|ui|{ui.label(egui::RichText::new("Search the web").color(Color32::LIGHT_GRAY));let field=ui.add_sized([(ui.available_width()-85.).max(80.),36.],egui::TextEdit::singleline(&mut self.search).hint_text("Search or enter a URL"));
                if ui.button("Search").clicked()||(field.lost_focus()&&ui.input(|i|i.key_pressed(egui::Key::Enter))){if !self.search.trim().is_empty(){tab.navigate(normalize(&self.search));self.search.clear();}}});
            });
        }
        egui::TopBottomPanel::bottom("status").show(ctx,|ui|{ui.horizontal(|ui|{ui.label("Velocity Native Engine 0.0.5");ui.separator();ui.label(if tab.pending.is_some(){"Loading"}else{"Preview · HTML/CSS/images"});});});
        let mut link=None;
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::WHITE)).show(ctx,|ui|{
            if let Some(e)=&tab.error{
                ui.add_space(18.);ui.colored_label(Color32::from_rgb(170,20,40),"Navigation failed");
                ui.label(egui::RichText::new(e).color(Color32::from_rgb(50,50,60)));
                if tab.address.starts_with("https://"){ui.label(egui::RichText::new("If this website only supports HTTP, enter its explicit http:// address. Certificate checks have not been disabled.").color(Color32::DARK_GRAY));}
                return;
            }
            let viewport_height=ui.available_height().max(100.);
            egui::ScrollArea::vertical().id_salt(("page",self.active,tab.scroll_epoch)).show(ui,|ui|{
                let width=ui.available_width().max(100.);let height=viewport_height;let painter=ui.painter().clone();
                if tab.cached.as_ref().is_none_or(|(w,h,_)|(*w-width).abs()>0.5||(*h-height).abs()>0.5){
                    tab.cached=Some((width,height,engine::layout_viewport(&tab.doc.root,&tab.doc.rules,width,height,|s,size|painter.layout_no_wrap(s.to_owned(),FontId::proportional(size),Color32::BLACK).size().x,&tab.doc.dimensions)));
                }
                let page=&tab.cached.as_ref().unwrap().2;
                let (rect,response)=ui.allocate_exact_size(Vec2::new(width,page.height.max(height).max(1.)),Sense::click());
                let p=ui.painter_at(rect);let clicked=if response.clicked(){response.interact_pointer_pos()}else{None};let hover=response.hover_pos();
                for command in page.commands.iter().cloned(){
                    match command{
                        engine::Paint::Rect{x,y,w,h,color,radius}=>{let r=Rect::from_min_size(rect.min+Vec2::new(x,y),Vec2::new(w,h));if p.clip_rect().intersects(r){p.rect_filled(r,radius.round().clamp(0.,80.) as u8,rgba(color));}},
                        engine::Paint::Image{x,y,w,h,src,link:href}=>{
                            let r=Rect::from_min_size(rect.min+Vec2::new(x,y),Vec2::new(w,h));if !p.clip_rect().intersects(r){continue;}
                            if !tab.textures.contains_key(&src){if let Some(img)=tab.doc.images.get(&src){tab.textures.insert(src.clone(),ctx.load_texture(&src,img.clone(),egui::TextureOptions::LINEAR));}}
                            if let Some(tex)=tab.textures.get(&src){p.image(tex.id(),r,Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.)),Color32::WHITE);}
                            if let Some(href)=href{if hover.is_some_and(|pt|r.contains(pt)){ctx.set_cursor_icon(egui::CursorIcon::PointingHand);}if clicked.is_some_and(|pt|r.contains(pt)){link=Some(href);}}
                        },
                        engine::Paint::Control{x,y,w,h,label}=>{
                            let r=Rect::from_min_size(rect.min+Vec2::new(x,y),Vec2::new(w,h));
                            if p.clip_rect().intersects(r){
                                p.rect_filled(r,4,Color32::from_rgb(239,241,245));
                                p.with_clip_rect(p.clip_rect().intersect(r)).text(r.left_center()+Vec2::new(7.,0.),Align2::LEFT_CENTER,label,FontId::proportional(13.),Color32::from_rgb(45,49,59));
                            }
                        },
                        engine::Paint::Text{x,y,w,h,size,color,text,link:href,underline}=>{
                            let pos=rect.min+Vec2::new(x,y);let r=Rect::from_min_size(pos,Vec2::new(w,h));if !p.clip_rect().intersects(r){continue;}
                            p.text(pos,Align2::LEFT_TOP,text,FontId::proportional(size),rgba(color));
                            if let Some(href)=href{
                                if underline{let line_y=pos.y+size+1.;p.line_segment([Pos2::new(pos.x,line_y),Pos2::new(pos.x+w,line_y)],egui::Stroke::new(1.,rgba(color)));}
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
    let mut viewport=egui::ViewportBuilder::default().with_inner_size([1280.,800.]).with_min_inner_size([760.,480.]);
    if let Some(icon)=resources::icon(){let rgba=icon.pixels.iter().flat_map(|p|p.to_srgba_unmultiplied()).collect();viewport=viewport.with_icon(egui::IconData{rgba,width:icon.size[0] as u32,height:icon.size[1] as u32});}
    let options=eframe::NativeOptions{viewport,..Default::default()};
    eframe::run_native("Velocity Engine Experimental",options,Box::new(|cc|{let mut visuals=egui::Visuals::dark();visuals.selection.bg_fill=Color32::from_rgb(130,28,57);visuals.widgets.active.bg_fill=Color32::from_rgb(100,35,54);cc.egui_ctx.set_visuals(visuals);Ok(Box::new(Browser::new()))}))
}
