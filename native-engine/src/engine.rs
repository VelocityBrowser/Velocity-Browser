//! Velocity's own minimal HTML/CSS/box-layout pipeline. No browser engine dependency.
use std::collections::BTreeMap;
pub type Color = [u8; 4];
pub type Attrs = BTreeMap<String, String>;
#[derive(Clone, Debug)]
pub enum Node { Text(String), Element { tag: String, attrs: Attrs, children: Vec<Node> } }
fn element(tag: &str, attrs: Attrs) -> Node {
    Node::Element { tag: tag.to_owned(), attrs, children: vec![] }
}
fn append(parent: &mut Node, node: Node) {
    if let Node::Element { children, .. } = parent { children.push(node); }
}
fn decode(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]); rest = &rest[i..];
        if let Some(j) = rest.find(';').filter(|j| *j <= 16) {
            let name = &rest[1..j];
            let c = match name {
                "amp"=>Some('&'), "lt"=>Some('<'), "gt"=>Some('>'), "quot"=>Some('"'), "apos"=>Some('\''), "nbsp"=>Some(' '),
                _ if name.starts_with("#x") || name.starts_with("#X") => u32::from_str_radix(&name[2..],16).ok().and_then(char::from_u32),
                _ if name.starts_with('#') => name[1..].parse::<u32>().ok().and_then(char::from_u32),
                _=>None
            };
            if let Some(c)=c { out.push(c); rest=&rest[j+1..]; continue; }
        }
        out.push('&'); rest=&rest[1..];
    }
    out.push_str(rest); out
}
fn tag_end(s: &str) -> Option<usize> {
    let mut q = None;
    for (i,c) in s.char_indices() {
        if let Some(v)=q { if c==v { q=None; } }
        else if c=='"' || c=='\'' { q=Some(c); }
        else if c=='>' { return Some(i); }
    } None
}
fn attrs(s: &str) -> Attrs {
    let mut map=Attrs::new(); let mut s=s.trim_start();
    while !s.is_empty() {
        let n=s.find(|c:char| c.is_whitespace() || c=='=' || c=='/').unwrap_or(s.len());
        if n==0 { s=&s[s.chars().next().unwrap().len_utf8()..]; continue; }
        let key=s[..n].to_ascii_lowercase(); s=s[n..].trim_start(); let mut value=String::new();
        if let Some(t)=s.strip_prefix('=') {
            s=t.trim_start();
            if let Some(q)=s.chars().next().filter(|c| *c=='"'||*c=='\'') {
                s=&s[1..]; let n=s.find(q).unwrap_or(s.len());
                value=decode(&s[..n]); s=&s[n..]; if s.starts_with(q) {s=&s[1..];}
            } else {
                let n=s.find(char::is_whitespace).unwrap_or(s.len()); value=decode(&s[..n]); s=&s[n..];
            }
        }
        map.insert(key,value); s=s.trim_start();
    } map
}
pub fn parse_html(html: &str) -> Node {
    let mut stack=vec![element("#document",Attrs::new())];
    let mut rest=html; let mut count=0;
    while !rest.is_empty() && count<40_000 {
        count+=1;
        if !rest.starts_with('<') {
            let n=rest.find('<').unwrap_or(rest.len());
            append(stack.last_mut().unwrap(),Node::Text(decode(&rest[..n]))); rest=&rest[n..]; continue;
        }
        if rest.starts_with("<!--") { rest=rest.find("-->").map(|i| &rest[i+3..]).unwrap_or(""); continue; }
        let Some(end)=tag_end(rest) else {append(stack.last_mut().unwrap(),Node::Text(decode(rest)));break;};
        let raw=rest[1..end].trim(); rest=&rest[end+1..];
        if raw.starts_with('!') || raw.starts_with('?') {continue;}
        let closing=raw.starts_with('/'); let raw=raw.trim_start_matches('/');
        let n=raw.find(|c:char| c.is_whitespace()||c=='/').unwrap_or(raw.len());
        let tag=raw[..n].to_ascii_lowercase();
        if tag.is_empty() || !tag.as_bytes()[0].is_ascii_alphabetic() {continue;}
        if closing {
            if let Some(i)=stack.iter().rposition(|n|matches!(n,Node::Element{tag:t,..} if t==&tag)) {
                while stack.len()>i && stack.len()>1 {let node=stack.pop().unwrap();append(stack.last_mut().unwrap(),node);}
            } continue;
        }
        let a=attrs(&raw[n..]);
        let mut node=element(&tag,a);
        if matches!(tag.as_str(),"script"|"style"|"textarea"|"title") {
            let close=format!("</{}",tag); let lower=rest.to_ascii_lowercase();
            let n=lower.find(&close).unwrap_or(rest.len());
            if tag!="script" {append(&mut node,Node::Text(if tag=="style" {rest[..n].to_owned()} else {decode(&rest[..n])}));}
            rest=&rest[n..]; if let Some(e)=rest.find('>') {rest=&rest[e+1..];} else {rest="";}
            append(stack.last_mut().unwrap(),node);continue;
        }
        if matches!(tag.as_str(),"area"|"base"|"br"|"col"|"embed"|"hr"|"img"|"input"|"link"|"meta"|"param"|"source"|"track"|"wbr") || raw.ends_with('/') || stack.len()>=96 {
            append(stack.last_mut().unwrap(),node);
        } else {stack.push(node);}
    }
    while stack.len()>1 {let n=stack.pop().unwrap();append(stack.last_mut().unwrap(),n);}
    stack.pop().unwrap()
}
pub fn text_content(n:&Node)->String {
    match n {Node::Text(t)=>t.clone(),Node::Element{children,..}=>children.iter().map(text_content).collect()}
}
pub fn title(n:&Node)->Option<String> {
    if let Node::Element{tag,children,..}=n {
        if tag=="title" {return Some(text_content(n));}
        return children.iter().find_map(title);
    } None
}
#[derive(Clone, Debug)]
pub struct Rule { selector:String, declarations:Vec<(String,String)>, specificity:u32 }
fn declarations(s:&str)->Vec<(String,String)> {
    s.split(';').filter_map(|p|p.split_once(':')).map(|(k,v)|(k.trim().to_ascii_lowercase(),v.trim().to_owned())).collect()
}
pub fn parse_css(s:&str)->Vec<Rule> {
    let mut cleaned=String::new();let mut rest=s;
    while let Some(i)=rest.find("/*"){cleaned.push_str(&rest[..i]);rest=rest[i+2..].find("*/").map(|j|&rest[i+2+j+2..]).unwrap_or("");}
    cleaned.push_str(rest);
    let mut rules=vec![];
    for p in cleaned.split('}') {
        if let Some((selectors,body))=p.split_once('{') {
            if selectors.contains('@') || body.contains('{') {continue;}
            for sel in selectors.split(',').map(str::trim).filter(|s|!s.is_empty()) {
                if sel.contains([':', '[', '>', '+', '~']) {continue;}
                let specificity=sel.matches('#').count() as u32*100 + sel.matches('.').count() as u32*10
                    + sel.split_whitespace().filter(|p|p.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)).count() as u32;
                rules.push(Rule{selector:sel.to_owned(),declarations:declarations(body),specificity});
                if rules.len()>=4000 {return rules;}
            }
        }
    } rules
}
pub fn styles(n:&Node)->Vec<Rule> {
    fn visit(n:&Node,out:&mut Vec<Rule>) {
        if let Node::Element{tag,children,..}=n {
            if tag=="style"{out.extend(parse_css(&text_content(n)));} else {for c in children{visit(c,out);}}
        }
    } let mut v=vec![];visit(n,&mut v);v
}
fn simple_match(s:&str,tag:&str,a:&Attrs)->bool {
    let first=s.find(['.','#']).unwrap_or(s.len());
    if first>0 && &s[..first]!="*" && !s[..first].eq_ignore_ascii_case(tag) {return false;}
    let mut rest=&s[first..];
    while !rest.is_empty(){
        let kind=rest.as_bytes()[0];rest=&rest[1..];
        let i=rest.find(['.','#']).unwrap_or(rest.len());let value=&rest[..i];rest=&rest[i..];
        let ok=if kind==b'#'{a.get("id").is_some_and(|x|x==value)}else{a.get("class").is_some_and(|x|x.split_whitespace().any(|p|p==value))};
        if !ok{return false;}
    }true
}
fn matches_selector(s:&str,tag:&str,a:&Attrs,anc:&[(String,Attrs)])->bool {
    let mut parts=s.split_whitespace().rev();
    let Some(last)=parts.next()else{return false;};
    if !simple_match(last,tag,a){return false;}
    let mut ancestors=anc.iter().rev();
    parts.all(|p|ancestors.any(|(t,a)|simple_match(p,t,a)))
}
#[derive(Clone,Copy,Debug,PartialEq)]
enum Display { Block,Inline,None }
#[derive(Clone,Debug)]
struct Style {display:Display,color:Color,bg:Option<Color>,size:f32,margin:f32,padding:f32,width:Option<f32>,height:Option<f32>}
fn color(s:&str)->Option<Color>{
    let s=s.trim().to_ascii_lowercase();
    if let Some(h)=s.strip_prefix('#'){
        let byte=|v:&str|u8::from_str_radix(v,16).ok();
        if h.is_ascii() && h.len()==6{return Some([byte(&h[0..2])?,byte(&h[2..4])?,byte(&h[4..6])?,255]);}
        if h.is_ascii() && h.len()==3{return Some([byte(&h[0..1])?*17,byte(&h[1..2])?*17,byte(&h[2..3])?*17,255]);}
    }
    if let Some(v)=s.strip_prefix("rgb(").and_then(|x|x.strip_suffix(')')){
        let c:Vec<_>=v.split(',').filter_map(|x|x.trim().parse::<u8>().ok()).collect();if c.len()==3{return Some([c[0],c[1],c[2],255]);}
    }
    Some(match s.as_str(){"white"=>[255,255,255,255],"black"=>[0,0,0,255],"red"=>[255,0,0,255],"green"=>[0,128,0,255],"blue"=>[0,0,255,255],"gray"|"grey"=>[128,128,128,255],"navy"=>[0,0,128,255],"purple"=>[128,0,128,255],"orange"=>[255,165,0,255],"transparent"=>[0,0,0,0],_=>return None})
}
fn length(s:&str,em:f32)->Option<f32>{
    let s=s.trim().split_whitespace().next()?;
    let v=if let Some(v)=s.strip_suffix("px"){v.parse::<f32>().ok()?}else if let Some(v)=s.strip_suffix("rem"){v.parse::<f32>().ok()?*16.}else if let Some(v)=s.strip_suffix("em"){v.parse::<f32>().ok()?*em}else{s.parse::<f32>().ok()?};
    v.is_finite().then_some(v.clamp(0.,2000.))
}
fn apply(s:&mut Style,d:&[(String,String)]){
    for (k,v) in d {let v=v.trim_end_matches("!important").trim();match k.as_str(){
        "display"=>s.display=match v{"none"=>Display::None,"inline"|"inline-block"=>Display::Inline,_=>Display::Block},
        "color"=>{if let Some(c)=color(v){s.color=c;}},
        "background"|"background-color"=>{if let Some(c)=color(v){s.bg=Some(c);}},
        "font-size"=>{if let Some(n)=length(v,s.size){s.size=n.clamp(6.,128.);}},
        "margin"=>{if let Some(n)=length(v,s.size){s.margin=n;}},
        "padding"=>{if let Some(n)=length(v,s.size){s.padding=n;}},
        "width"=>s.width=length(v,s.size),"height"|"min-height"=>s.height=length(v,s.size),_=>{}
    }}
}
fn computed(tag:&str,a:&Attrs,parent:&Style,rules:&[Rule],anc:&[(String,Attrs)])->Style {
    let mut s=Style{display:Display::Inline,color:parent.color,bg:None,size:parent.size,margin:0.,padding:0.,width:None,height:None};
    match tag {
        "head"|"script"|"style"|"title"|"meta"|"link"|"noscript"|"svg"|"template"|"iframe"=>s.display=Display::None,
        "#document"|"html"|"body"|"main"|"article"|"section"|"header"|"footer"|"nav"|"div"|"ul"|"ol"|"li"|"p"|"pre"|"blockquote"|"form"|"table"|"tr"|"hr"|"h1"|"h2"|"h3"|"h4"|"h5"|"h6"=>s.display=Display::Block,
        _=>{}
    }
    match tag {"body"=>s.margin=8.,"p"|"ul"|"ol"|"blockquote"=>s.margin=8.,"h1"=>{s.size=32.;s.margin=12.;},"h2"=>{s.size=25.;s.margin=10.;},"h3"=>{s.size=20.;s.margin=8.;},"a"=>s.color=[20,91,190,255],"small"=>s.size*=0.85,_=>{}}
    let mut applicable:Vec<_>=rules.iter().enumerate().filter(|(_,r)|matches_selector(&r.selector,tag,a,anc)).collect();
    applicable.sort_by_key(|(i,r)|(r.specificity,*i));for (_,r) in applicable {apply(&mut s,&r.declarations);}
    if let Some(v)=a.get("style"){apply(&mut s,&declarations(v));}
    if a.contains_key("hidden"){s.display=Display::None;}
    if matches!(tag,"head"|"script"|"style"|"title"|"meta"|"link"|"template"|"iframe"){s.display=Display::None;}
    s
}
#[derive(Clone,Debug)]
pub enum Paint {Rect{x:f32,y:f32,w:f32,h:f32,color:Color},Text{x:f32,y:f32,w:f32,h:f32,size:f32,color:Color,text:String,link:Option<String>}}
#[derive(Clone,Debug)]
pub struct Page {pub commands:Vec<Paint>,pub height:f32}
struct Flow {left:f32,right:f32,x:f32,y:f32,line:f32,space:bool}
impl Flow {
    fn new(left:f32,right:f32,y:f32)->Self{Self{left,right,x:left,y,line:0.,space:false}}
    fn flush(&mut self){self.y+=self.line;self.x=self.left;self.line=0.;self.space=false;}
}
fn emit_text(t:&str,s:&Style,link:Option<&str>,f:&mut Flow,out:&mut Vec<Paint>,measure:&impl Fn(&str,f32)->f32){
    for part in t.split_inclusive(char::is_whitespace){
        let word=part.trim(); if word.is_empty(){f.space=true;continue;}
        let h=s.size*1.35;let gap=if f.space&&f.x>f.left{measure(" ",s.size)}else{0.};let w=measure(word,s.size);
        if f.x+gap+w>f.right&&f.x>f.left{f.flush();}else{f.x+=gap;}
        out.push(Paint::Text{x:f.x,y:f.y,w,h,size:s.size,color:s.color,text:word.to_owned(),link:link.map(str::to_owned)});
        f.x+=w;f.line=f.line.max(h);f.space=part.ends_with(char::is_whitespace);
    }
}
fn walk(n:&Node,parent:&Style,rules:&[Rule],anc:&mut Vec<(String,Attrs)>,link:Option<&str>,f:&mut Flow,out:&mut Vec<Paint>,measure:&impl Fn(&str,f32)->f32){
    if out.len()>80_000 || f.y>200_000.{return;}
    match n{
        Node::Text(t)=>emit_text(t,parent,link,f,out,measure),
        Node::Element{tag,attrs,children}=>{
            let s=computed(tag,attrs,parent,rules,anc);if s.display==Display::None{return;}
            let link=if tag=="a"{attrs.get("href").map(String::as_str).or(link)}else{link};
            if tag=="br"{if f.line==0.{f.line=s.size*1.35;}f.flush();return;}
            if tag=="img"{let alt=attrs.get("alt").map(String::as_str).unwrap_or("Image");emit_text(&format!("[{}]",alt),&s,link,f,out,measure);return;}
            anc.push((tag.clone(),attrs.clone()));
            if s.display==Display::Block{
                f.flush();let m=s.margin.min((f.right-f.left).max(0.)/4.);let x=f.left+m;let y=f.y+m;
                let w=s.width.unwrap_or(f.right-f.left-2.*m).min(f.right-x).max(1.);
                let pad=s.padding.min(w/3.);
                let mut inner=Flow::new(x+pad,(x+w-pad).max(x+pad+1.),y+pad);
                let index=out.len();
                if tag=="hr"{out.push(Paint::Rect{x,y,w,h:1.,color:[160,160,160,255]});inner.y+=1.;}
                if tag=="li"{emit_text("• ",&s,link,&mut inner,out,measure);}
                for child in children{walk(child,&s,rules,anc,link,&mut inner,out,measure);}
                inner.flush();let h=(inner.y-y+pad).max(s.height.unwrap_or(0.));
                if let Some(color)=s.bg{out.insert(index,Paint::Rect{x,y,w,h,color});}
                f.y=y+h+m;
            }else{for child in children{walk(child,&s,rules,anc,link,f,out,measure);}}
            anc.pop();
        }
    }
}
pub fn layout(root:&Node,rules:&[Rule],width:f32,measure:impl Fn(&str,f32)->f32)->Page {
    let s=Style{display:Display::Block,color:[28,28,32,255],bg:None,size:16.,margin:0.,padding:0.,width:None,height:None};
    let mut commands=vec![];let mut flow=Flow::new(0.,width.max(1.),0.);
    walk(root,&s,rules,&mut vec![],None,&mut flow,&mut commands,&measure);flow.flush();
    Page{commands,height:flow.y.max(1.)}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn parser_entities_and_raw_script(){let n=parse_html("<title>Hi &amp; bye</title><p class='a'>Hello <a href='/x'>world</a></p><script>bad < text</script>");assert_eq!(title(&n).as_deref(),Some("Hi & bye"));assert!(!text_content(&n).contains("bad"));}
    #[test] fn css_cascade_and_link_layout(){let n=parse_html("<style>p{color:red}.a{color:#123456} #x{color:blue}</style><p class=a id=x><a href='/a' style='color:green'>hello</a></p>");let p=layout(&n,&styles(&n),300.,|t,s|t.len() as f32*s/2.);assert!(p.commands.iter().any(|c|matches!(c,Paint::Text{text,link:Some(l),color:[0,128,0,255],..} if text=="hello"&&l=="/a")));}
    #[test] fn block_background_and_wrap(){let n=parse_html("<div style='background:#abc;padding:4px'>one two three four five six</div>");let p=layout(&n,&styles(&n),65.,|t,s|t.len() as f32*s/2.);assert!(matches!(p.commands[0],Paint::Rect{color:[170,187,204,255],..}));assert!(p.height>40.);}
}
