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
        // Recover common omitted end tags in ordinary HTML documents.
        let block=matches!(tag.as_str(),"address"|"article"|"aside"|"blockquote"|"div"|"dl"|"fieldset"|"footer"|"form"|"h1"|"h2"|"h3"|"h4"|"h5"|"h6"|"header"|"hr"|"main"|"nav"|"ol"|"p"|"pre"|"section"|"table"|"ul");
        if block || matches!(tag.as_str(),"li"|"dt"|"dd"|"tr"|"td"|"th"|"option"|"body"){
            let mut found=None;
            for i in (1..stack.len()).rev(){
                if let Node::Element{tag:t,..}=&stack[i]{
                    if (block && t=="p") || (tag=="li"&&t=="li") ||
                        (matches!(tag.as_str(),"dt"|"dd")&&matches!(t.as_str(),"dt"|"dd")) ||
                        (matches!(tag.as_str(),"td"|"th")&&matches!(t.as_str(),"td"|"th")) ||
                        (tag=="tr"&&t=="tr") || (tag=="option"&&t=="option") || (tag=="body"&&t=="head"){
                        found=Some(i);break;
                    }
                    if matches!(t.as_str(),"body"|"html"|"table"|"ul"|"ol"|"select"|"dl"){break;}
                }
            }
            if let Some(i)=found{while stack.len()>i{let node=stack.pop().unwrap();append(stack.last_mut().unwrap(),node);}}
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
pub struct Rule { selector:String, declarations:Vec<(String,String)>, specificity:u32, media:Vec<String> }
fn declarations(s:&str)->Vec<(String,String)> {
    s.split(';').filter_map(|p|p.split_once(':')).map(|(k,v)|(k.trim().to_ascii_lowercase(),v.trim().to_owned())).collect()
}
pub fn parse_css(s:&str)->Vec<Rule> {
    let mut cleaned=String::new();let mut rest=s;
    while let Some(i)=rest.find("/*"){cleaned.push_str(&rest[..i]);rest=rest[i+2..].find("*/").map(|j|&rest[i+2+j+2..]).unwrap_or("");}
    cleaned.push_str(rest);
    fn scan(s:&str,start:usize,targets:&[char])->Option<(usize,char)>{
        let mut quote=None;let mut escaped=false;let mut parens=0usize;
        for (offset,ch) in s[start..].char_indices(){
            if escaped{escaped=false;continue;}
            if ch=='\\'{escaped=true;continue;}
            if let Some(q)=quote{if ch==q{quote=None;}continue;}
            if ch=='"'||ch=='\''{quote=Some(ch);continue;}
            if ch=='('{parens+=1;continue;}
            if ch==')'{parens=parens.saturating_sub(1);continue;}
            if parens==0&&targets.contains(&ch){return Some((start+offset,ch));}
        }None
    }
    fn walk_rules(s:&str,media:&[String],depth:usize,out:&mut Vec<Rule>){
        if depth>12{return;}
        let mut pos=0;
        while pos<s.len()&&out.len()<4000{
            let Some((open,kind))=scan(s,pos,&['{',';','}'])else{break;};
            if kind!='{'{pos=open+1;continue;}
            let header=s[pos..open].trim();
            let mut cursor=open+1;let mut nesting=1;let mut close=None;
            while let Some((i,ch))=scan(s,cursor,&['{','}']){
                if ch=='{'{nesting+=1;}else{nesting-=1;if nesting==0{close=Some(i);break;}}
                cursor=i+1;
            }
            let Some(close)=close else{break;};
            let body=&s[open+1..close];pos=close+1;
            if let Some(query)=header.strip_prefix("@media"){
                let mut queries=media.to_vec();queries.push(query.trim().to_owned());walk_rules(body,&queries,depth+1,out);
            }else if header.starts_with("@layer "){walk_rules(body,media,depth+1,out);}
            else if !header.starts_with('@'){
                for sel in header.split(',').map(str::trim).filter(|s|!s.is_empty()){
                    let root=sel==":root";let sel=if root{"html"}else{sel.strip_suffix(":link").or_else(||sel.strip_suffix(":any-link")).unwrap_or(sel)};
                    if sel.contains([':', '+', '~']){continue;}
                    let specificity=sel.matches('#').count() as u32*100+(sel.matches('.').count()+sel.matches('[').count()+usize::from(root)) as u32*10+sel.split_whitespace().filter(|p|p.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)).count() as u32;
                    out.push(Rule{selector:sel.to_owned(),declarations:declarations(body),specificity,media:media.to_vec()});
                    if out.len()>=4000{break;}
                }
            }
        }
    }
    let mut rules=vec![];walk_rules(&cleaned,&[],0,&mut rules);rules
}
fn media_matches(query:&str,w:f32,h:f32)->bool{
    query.split(',').any(|q|{
        let q=q.trim().to_ascii_lowercase();
        if q.contains("print")||q.starts_with("not ")||q.contains("prefers-"){return false;}
        let mut rest=q.as_str();
        while let Some(i)=rest.find('('){
            let Some(j)=rest[i+1..].find(')')else{return false;};
            let test=&rest[i+1..i+1+j];rest=&rest[i+j+2..];
            let Some((k,v))=test.split_once(':')else{return false;};
            let k=k.trim();let v=v.trim();
            if k=="orientation"{if (v=="landscape"&&w<h)||(v=="portrait"&&w>=h){return false;}continue;}
            let Some(n)=length(v,16.)else{return false;};
            let ok=match k{"min-width"=>w>=n,"max-width"=>w<=n,"min-height"=>h>=n,"max-height"=>h<=n,"width"=>(w-n).abs()<1.,"height"=>(h-n).abs()<1.,_=>false};
            if !ok{return false;}
        }
        q.starts_with("screen")||q.starts_with("all")||q.starts_with('(')
    })
}
pub fn styles(n:&Node)->Vec<Rule> {
    fn visit(n:&Node,out:&mut Vec<Rule>) {
        if let Node::Element{tag,children,..}=n {
            if tag=="style"{out.extend(parse_css(&text_content(n)));} else {for c in children{visit(c,out);}}
        }
    } let mut v=vec![];visit(n,&mut v);v
}
fn simple_match(s:&str,tag:&str,a:&Attrs)->bool {
    if let Some(start)=s.find('['){
        let Some(end)=s[start+1..].find(']').map(|i|start+1+i)else{return false;};
        let expr=s[start+1..end].trim();
        let matched=if let Some((k,v))=expr.split_once('='){
            a.get(k.trim()).is_some_and(|x|x==v.trim().trim_matches(['\'','"']))
        }else{a.contains_key(expr)};
        if !matched{return false;}
        let remaining=format!("{}{}",&s[..start],&s[end+1..]);
        return remaining.is_empty()||simple_match(&remaining,tag,a);
    }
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
    let normalized=s.replace('>'," > ");
    let mut parts=normalized.split_whitespace().rev();
    let Some(last)=parts.next()else{return false;};
    if !simple_match(last,tag,a){return false;}
    let mut ancestors=anc.iter().rev();
    while let Some(p)=parts.next(){
        if p==">"{let Some(q)=parts.next()else{return false;};if !ancestors.next().is_some_and(|(t,a)|simple_match(q,t,a)){return false;}}
        else if !ancestors.any(|(t,a)|simple_match(p,t,a)){return false;}
    }true
}
#[derive(Clone,Copy,Debug,PartialEq)]
enum Display { Block,Inline,Flex,Grid,Table,Row,Cell,None }
#[derive(Clone,Debug)]
struct Style {display:Display,color:Color,bg:Option<Color>,size:f32,margin:f32,padding:f32,width:Option<f32>,height:Option<f32>,width_percent:Option<f32>,max_width:Option<f32>,gap:f32,columns:usize,column_flow:bool,wrap:bool,line_height:Option<f32>,radius:f32,margin_auto:bool,margin_y:Option<f32>,margin_x:Option<f32>,viewport_w:f32,viewport_h:f32,max_height:Option<f32>,underline:bool,align_center:bool,max_width_percent:Option<f32>,height_auto:bool,list_marker:bool,font_base:f32,hidden:bool,positioned:bool,clipped:bool,offscreen:bool,vars:BTreeMap<String,String>,flex_grow:f32,flex_basis:Option<f32>}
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
fn css_length(v:&str,s:&Style)->Option<f32>{
    let v=v.trim();
    let value=if let Some(n)=v.strip_suffix("vw"){n.parse::<f32>().ok()?*s.viewport_w/100.}
        else if let Some(n)=v.strip_suffix("vh"){n.parse::<f32>().ok()?*s.viewport_h/100.}
        else{return length(v,s.size);};
    value.is_finite().then_some(value.clamp(0.,10000.))
}
fn resolve_vars(value:&str,vars:&BTreeMap<String,String>,depth:usize)->Option<String>{
    if depth>8{return None;}
    let Some(start)=value.find("var(")else{return Some(value.to_owned());};
    let mut level=1;let mut end=None;
    for (i,ch) in value[start+4..].char_indices(){if ch=='(' {level+=1;}else if ch==')'{level-=1;if level==0{end=Some(start+4+i);break;}}}
    let end=end?;let args=&value[start+4..end];
    let (name,fallback)=args.split_once(',').map(|(k,v)|(k.trim(),Some(v.trim()))).unwrap_or((args.trim(),None));
    let replacement=vars.get(name).and_then(|v|resolve_vars(v,vars,depth+1)).or_else(||fallback.and_then(|v|resolve_vars(v,vars,depth+1)))?;
    let result=format!("{}{}{}",&value[..start],replacement,&value[end+1..]);
    if result.len()>16384{return None;}resolve_vars(&result,vars,depth+1)
}
fn apply(s:&mut Style,d:&[(String,String)]){
    for (k,v) in d {
        if k.starts_with("--"){continue;}
        let Some(resolved)=resolve_vars(v.trim_end_matches("!important").trim(),&s.vars,0)else{continue;};
        let v=resolved.trim();match k.as_str(){
        "display"=>s.display=match v{"none"=>Display::None,"inline"|"inline-block"=>Display::Inline,"flex"|"inline-flex"=>Display::Flex,"grid"|"inline-grid"=>Display::Grid,"table"|"inline-table"=>Display::Table,"table-row"=>Display::Row,"table-cell"=>Display::Cell,"table-row-group"|"table-header-group"|"table-footer-group"=>Display::Block,"contents"=>Display::Inline,_=>s.display},
        "color"=>{if let Some(c)=color(v){s.color=c;}},
        "background"|"background-color"=>{if let Some(c)=color(v){s.bg=Some(c);}},
        "font-size"=>{let n=if let Some(p)=v.strip_suffix('%'){p.parse::<f32>().ok().filter(|x|x.is_finite()).map(|x|s.font_base*x/100.)}else if v.ends_with("em")&&!v.ends_with("rem"){length(v,s.font_base)}else if v=="inherit"{Some(s.font_base)}else{css_length(v,s)};if let Some(n)=n{s.size=n.clamp(6.,128.);}},
        "visibility"=>s.hidden=matches!(v,"hidden"|"collapse"),
        "position"=>s.positioned=matches!(v,"absolute"|"fixed"),
        "clip"=>s.clipped=v.starts_with("rect("),
        "clip-path"=>s.clipped=v.starts_with("inset(50%"),
        "left"|"top"|"inset-inline-start"|"inset-block-start"=>{if v.starts_with('-'){let magnitude=v.trim_start_matches('-').trim_end_matches("px").parse::<f32>().unwrap_or(0.);if magnitude>=100.{s.offscreen=true;}}},
        "flex-grow"=>s.flex_grow=v.parse::<f32>().ok().filter(|x|x.is_finite()).unwrap_or(0.).clamp(0.,100.),
        "flex-basis"=>s.flex_basis=css_length(v,s),
        "flex"=>{if let Some(first)=v.split_whitespace().next(){s.flex_grow=first.parse::<f32>().ok().filter(|x|x.is_finite()).unwrap_or(if first=="auto"{1.}else{0.}).clamp(0.,100.);}},
        "margin"=>{
            let values:Vec<_>=v.split_whitespace().collect();
            if let Some(first)=values.first(){s.margin_y=css_length(first,s);if let Some(n)=s.margin_y{s.margin=n;}}
            let horizontal=values.get(1).or_else(||values.first()).copied().unwrap_or("");
            s.margin_auto=horizontal=="auto" && values.get(3).is_none_or(|x|*x=="auto");
            s.margin_x=css_length(horizontal,s);
        },
        "margin-inline"=>{s.margin_auto=v=="auto";s.margin_x=css_length(v,s);},
        "margin-block"=>s.margin_y=css_length(v,s),
        "padding"=>{if let Some(n)=length(v,s.size){s.padding=n;}},
        "width"=>{s.width=css_length(v,s);s.width_percent=v.strip_suffix('%').and_then(|n|n.parse::<f32>().ok()).filter(|n|n.is_finite()).map(|n|n.clamp(0.,100.)/100.);},
        "max-width"=>{s.max_width=css_length(v,s);s.max_width_percent=v.strip_suffix('%').and_then(|n|n.parse::<f32>().ok()).filter(|n|n.is_finite()).map(|n|n.clamp(0.,100.)/100.);},
        "height"=>{s.height=css_length(v,s);s.height_auto=v=="auto";},
        "min-height"=>{if let Some(n)=css_length(v,s){s.height=Some(s.height.unwrap_or(0.).max(n));}},
        "list-style"|"list-style-type"=>s.list_marker=!v.split_whitespace().any(|x|x=="none"),
        "max-height"=>s.max_height=css_length(v,s),
        "text-decoration"|"text-decoration-line"=>s.underline=v.split_whitespace().any(|x|x=="underline"),
        "text-align"=>s.align_center=v=="center",
        "gap"|"column-gap"=>{if let Some(n)=length(v,s.size){s.gap=n;}},
        "flex-direction"=>s.column_flow=v.starts_with("column"),
        "flex-wrap"=>s.wrap=v!="nowrap",
        "grid-template-columns"=>{if let Some(rest)=v.strip_prefix("repeat("){if let Some((n,_))=rest.split_once(','){s.columns=n.trim().parse::<usize>().unwrap_or(2).clamp(1,12);}}else{s.columns=v.split_whitespace().count().clamp(1,12);}},
        "line-height"=>s.line_height=if v.ends_with("px")||v.ends_with("em"){length(v,s.size)}else{v.parse::<f32>().ok().filter(|n|n.is_finite()).map(|n|(n*s.size).clamp(6.,256.))},
        "border-radius"=>{if let Some(n)=length(v,s.size){s.radius=n.min(80.);}},_=>{}
    }}
}
fn computed(tag:&str,a:&Attrs,parent:&Style,rules:&[Rule],anc:&[(String,Attrs)])->Style {
    let mut s=Style{display:Display::Inline,color:parent.color,bg:None,size:parent.size,margin:0.,padding:0.,width:None,height:None,width_percent:None,max_width:None,gap:0.,columns:2,column_flow:false,wrap:false,line_height:None,radius:0.,margin_auto:false,margin_y:None,margin_x:None,viewport_w:parent.viewport_w,viewport_h:parent.viewport_h,max_height:None,underline:parent.underline,align_center:parent.align_center,max_width_percent:None,height_auto:false,list_marker:parent.list_marker,font_base:parent.size,hidden:parent.hidden,positioned:false,clipped:false,offscreen:false,vars:parent.vars.clone(),flex_grow:0.,flex_basis:None};
    match tag {
        "head"|"script"|"style"|"title"|"meta"|"link"|"noscript"|"svg"|"template"|"iframe"|"option"|"datalist"=>s.display=Display::None,
        "table"=>s.display=Display::Table,"tr"=>s.display=Display::Row,"td"|"th"=>s.display=Display::Cell,
        "#document"|"html"|"body"|"main"|"article"|"section"|"header"|"footer"|"nav"|"div"|"ul"|"ol"|"li"|"p"|"pre"|"blockquote"|"form"|"tbody"|"thead"|"tfoot"|"hr"|"h1"|"h2"|"h3"|"h4"|"h5"|"h6"=>s.display=Display::Block,
        _=>{}
    }
    match tag {"body"=>s.margin=8.,"p"|"ul"|"ol"|"blockquote"=>s.margin=8.,"h1"=>{s.size=32.;s.margin=12.;},"h2"=>{s.size=25.;s.margin=10.;},"h3"=>{s.size=20.;s.margin=8.;},"a"=>{s.color=[20,91,190,255];s.underline=true;},"small"=>s.size*=0.85,_=>{}}
    if let Some(v)=a.get("bgcolor").and_then(|v|color(v)){s.bg=Some(v);}
    if let Some(v)=a.get("width"){
        if let Some(n)=v.strip_suffix('%').and_then(|v|v.parse::<f32>().ok()).filter(|n|n.is_finite()){s.width_percent=Some(n.clamp(0.,100.)/100.);}
        else{s.width=length(v,s.size);}
    }
    if let Some(v)=a.get("height").and_then(|v|length(v,s.size)){s.height=Some(v);}
    if a.get("align").is_some_and(|v|v.eq_ignore_ascii_case("center")){s.align_center=true;if matches!(s.display,Display::Table|Display::Block){s.margin_auto=true;}}
    if tag=="center"{s.display=Display::Block;s.align_center=true;}
    if tag=="table"&&anc.last().is_some_and(|(t,_)|t=="center"){s.margin_auto=true;}
    if matches!(tag,"td"|"th"){s.padding=2.;}
    let mut applicable:Vec<_>=rules.iter().enumerate().filter(|(_,r)|r.media.iter().all(|q|media_matches(q,parent.viewport_w,parent.viewport_h))&&matches_selector(&r.selector,tag,a,anc)).collect();
    applicable.sort_by_key(|(i,r)|(r.specificity,*i));
    let inline=a.get("style").map(|v|declarations(v)).unwrap_or_default();
    let all:Vec<_>=applicable.iter().flat_map(|(_,r)|r.declarations.iter()).chain(inline.iter()).collect();
    // Resolve inherited custom properties before normal declarations. Important wins over normal.
    for important in [false,true] {
        for (k,v) in &all{if k.starts_with("--")&&v.trim_end().ends_with("!important")==important&&s.vars.len()<1024{s.vars.insert(k.to_string(),v.trim_end_matches("!important").trim().to_owned());}}
    }
    let mut winning=BTreeMap::<String,(usize,String)>::new();
    for important in [false,true]{
        for (i,(k,v)) in all.iter().enumerate(){if !k.starts_with("--")&&v.trim_end().ends_with("!important")==important{winning.insert(k.to_string(),(i,v.to_string()));}}
    }
    // Compute font size first, so other em lengths reference the final size.
    if let Some((_,v))=winning.remove("font-size"){apply(&mut s,&[("font-size".into(),v)]);}
    let mut ordered:Vec<_>=winning.into_iter().collect();ordered.sort_by_key(|(_, (i,v))|(v.trim_end().ends_with("!important"),*i));
    for (k,(_,v)) in ordered{apply(&mut s,&[(k,v)]);}
    if s.hidden||(s.positioned&&(s.clipped||s.offscreen||(s.width.is_some_and(|w|w<=1.)&&s.height.is_some_and(|h|h<=1.)))){s.display=Display::None;}
    if a.contains_key("hidden")||(tag=="input"&&a.get("type").is_some_and(|t|t.eq_ignore_ascii_case("hidden"))){s.display=Display::None;}
    if matches!(tag,"head"|"script"|"style"|"title"|"meta"|"link"|"template"|"iframe"){s.display=Display::None;}
    s
}
#[derive(Clone,Debug)]
pub enum Paint {Rect{x:f32,y:f32,w:f32,h:f32,color:Color,radius:f32},Image{x:f32,y:f32,w:f32,h:f32,src:String,link:Option<String>},Text{x:f32,y:f32,w:f32,h:f32,size:f32,color:Color,text:String,link:Option<String>,underline:bool},Control{x:f32,y:f32,w:f32,h:f32,label:String}}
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
        let h=s.line_height.unwrap_or(s.size*1.35).max(s.size);let gap=if f.space&&f.x>f.left{measure(" ",s.size)}else{0.};let w=measure(word,s.size);
        let available=(f.right-f.left).max(1.);
        if w>available && word.chars().count()>1{
            if f.x>f.left{f.flush();}
            let mut chunk=String::new();
            for ch in word.chars().take(8192){
                chunk.push(ch);
                if measure(&chunk,s.size)>available&&chunk.chars().count()>1{
                    chunk.pop();let cw=measure(&chunk,s.size);
                    out.push(Paint::Text{x:f.x,y:f.y,w:cw,h,size:s.size,color:s.color,text:std::mem::take(&mut chunk),link:link.map(str::to_owned),underline:s.underline});
                    f.line=h;f.flush();chunk.push(ch);
                }
                if out.len()>80_000{return;}
            }
            if !chunk.is_empty(){let cw=measure(&chunk,s.size);out.push(Paint::Text{x:f.x,y:f.y,w:cw,h,size:s.size,color:s.color,text:chunk,link:link.map(str::to_owned),underline:s.underline});f.x+=cw;f.line=f.line.max(h);}
            f.space=part.ends_with(char::is_whitespace);continue;
        }
        if f.x+gap+w>f.right&&f.x>f.left{f.flush();}else{f.x+=gap;}
        out.push(Paint::Text{x:f.x,y:f.y,w,h,size:s.size,color:s.color,text:word.to_owned(),link:link.map(str::to_owned),underline:s.underline});
        f.x+=w;f.line=f.line.max(h);f.space=part.ends_with(char::is_whitespace);
    }
}
fn walk(n:&Node,parent:&Style,rules:&[Rule],anc:&mut Vec<(String,Attrs)>,link:Option<&str>,f:&mut Flow,out:&mut Vec<Paint>,measure:&impl Fn(&str,f32)->f32,images:&BTreeMap<String,(u32,u32)>){
    if out.len()>80_000 || f.y>200_000.{return;}
    match n{
        Node::Text(t)=>emit_text(t,parent,link,f,out,measure),
        Node::Element{tag,attrs,children}=>{
            let s=computed(tag,attrs,parent,rules,anc);if s.display==Display::None{return;}
            let link=if tag=="a"{attrs.get("href").map(String::as_str).or(link)}else{link};
            // Until containing-block positioning is implemented, omit out-of-flow overlays
            // rather than placing them as full-width blocks over readable document content.
            if s.positioned{return;}
            if tag=="br"{if f.line==0.{f.line=s.size*1.35;}f.flush();return;}
            if matches!(tag.as_str(),"input"|"select"|"button"|"textarea"){
                // Non-interactive controls remain visually distinct. Do not pretend submissions work.
                let label=if tag=="select"{
                    let opts:Vec<_>=children.iter().filter(|n|matches!(n,Node::Element{tag,..} if tag=="option")).collect();
                    opts.iter().find(|n|matches!(n,Node::Element{attrs,..} if attrs.contains_key("selected"))).or_else(||opts.first()).map(|n|text_content(n)).unwrap_or_else(||"Choose".into())
                }else if tag=="button"{text_content(n)}
                else{attrs.get("placeholder").or_else(||attrs.get("value")).cloned().unwrap_or_else(||if tag=="textarea"{"Text area".into()}else{"Input".into()})};
                let kind=attrs.get("type").map(String::as_str).unwrap_or("");
                let label=if kind=="password"{"Password".into()}else if matches!(kind,"checkbox"|"radio"){if attrs.contains_key("checked"){"[x]".into()}else{"[ ]".into()}}else{label};
                let w=s.width.unwrap_or_else(||(measure(&label,s.size)+30.).clamp(52.,250.)).min((f.right-f.left).max(1.));
                let h=s.height.unwrap_or(28.).clamp(18.,100.);
                if f.x+w>f.right{f.flush();}
                out.push(Paint::Control{x:f.x,y:f.y,w,h,label});f.x+=w+4.;f.line=f.line.max(h);return;
            }
            if tag=="img"{
                if let Some((src,(iw,ih)))=attrs.get("src").and_then(|src|images.get(src).map(|dim|(src,*dim))) {
                    let available=(f.right-f.left).max(1.);
                    let attrw=attrs.get("width").and_then(|v|length(v,s.size));
                    let attrh=attrs.get("height").and_then(|v|length(v,s.size));
                    let explicit_h=if s.height_auto{None}else{s.height.or(attrh)};
                    let explicit_w=s.width.or(s.width_percent.map(|p|p*available)).or(attrw);
                    let natural_w=explicit_w.or(explicit_h.map(|h|h*iw as f32/ih.max(1) as f32)).unwrap_or((iw as f32).min(640.)).max(1.);
                    // Preserve intrinsic aspect ratio when HTML width/height hints are scaled down.
                    let max_w=s.max_width.or(s.max_width_percent.map(|p|p*available)).unwrap_or(available).min(available);
                    let mut w=natural_w.min(max_w).max(1.);
                    let natural_h=explicit_h.unwrap_or(natural_w*ih as f32/iw.max(1) as f32);
                    let mut h=(natural_h*w/natural_w).clamp(1.,2000.);
                    // Temporary preview guard until full replaced-element sizing is implemented.
                    let max_h=s.max_height.unwrap_or((s.viewport_h*0.65).clamp(120.,600.));
                    if h>max_h.max(1.){w=(w*max_h.max(1.)/h).max(1.);h=max_h.max(1.);}
                    if w==0.||h==0.{return;}
                    if s.display!=Display::Inline || f.x+w>f.right {f.flush();}
                    out.push(Paint::Image{x:f.x,y:f.y,w,h,src:src.clone(),link:link.map(str::to_owned)});
                    f.x+=w;f.line=f.line.max(h);if s.display!=Display::Inline{f.flush();}
                    return;
                }
                let alt=attrs.get("alt").map(String::as_str).unwrap_or("Image");emit_text(&format!("[{}]",alt),&s,link,f,out,measure);return;
            }
            anc.push((tag.clone(),attrs.clone()));
            if matches!(s.display,Display::Block|Display::Flex|Display::Grid|Display::Table|Display::Row|Display::Cell){
                f.flush();
                let my=s.margin_y.unwrap_or(s.margin);
                let mx=if s.margin_auto{0.}else{s.margin_x.unwrap_or(s.margin).min((f.right-f.left).max(0.)/4.)};
                let avail=(f.right-f.left-2.*mx).max(1.);
                let w=if s.display==Display::Cell{avail}else{s.width.or(s.width_percent.map(|p|p*avail)).unwrap_or(avail).min(s.max_width.or(s.max_width_percent.map(|p|p*avail)).unwrap_or(avail)).min(avail).max(1.)};
                let x=f.left+if s.margin_auto{(f.right-f.left-w).max(0.)/2.}else{mx};
                let y=f.y+my;
                let pad=s.padding.min(w/3.);
                let mut inner=Flow::new(x+pad,(x+w-pad).max(x+pad+1.),y+pad);
                let index=out.len();
                if tag=="hr"{out.push(Paint::Rect{x,y,w,h:1.,color:[160,160,160,255],radius:0.});inner.y+=1.;}
                if tag=="li"&&s.list_marker{emit_text("• ",&s,link,&mut inner,out,measure);}
                if s.display==Display::Row{
                    // Basic row layout. Fixed-size cells reserve their width; remaining cells share free space.
                    let cells:Vec<_>=children.iter().filter(|c|matches!(c,Node::Element{tag,..} if tag=="td"||tag=="th")).collect();
                    if cells.is_empty(){for child in children{walk(child,&s,rules,anc,link,&mut inner,out,measure,images);}}
                    else{
                        let total=(inner.right-inner.left).max(1.);
                        let specs:Vec<_>=cells.iter().map(|cell|{
                            if let Node::Element{tag,attrs,..}=cell{
                                let cs=computed(tag,attrs,&s,rules,anc);
                                let span=attrs.get("colspan").and_then(|v|v.parse::<usize>().ok()).unwrap_or(1).clamp(1,24) as f32;
                                let txt=text_content(cell);let short=txt.trim().chars().count()<=5 && span==1.;
                                let fixed=cs.width.or(cs.width_percent.map(|p|p*total)).or_else(||if txt.trim().is_empty(){Some((span*22.).min(120.))}else if short{Some((measure(txt.trim(),cs.size)+14.).clamp(20.,90.))}else{None});
                                (fixed,span)
                            }else{(None,1.)}
                        }).collect();
                        let fixed: f32=specs.iter().filter_map(|(w,_)|*w).sum();
                        let units:f32=specs.iter().filter(|(w,_)|w.is_none()).map(|(_,s)|*s).sum();
                        let scale=if fixed>total*0.85&&units>0.{total*0.85/fixed}else if fixed>total{total/fixed}else{1.};
                        let rest=(total-fixed*scale).max(0.);
                        let y=inner.y;let mut x=inner.left;let mut bottom=y;
                        for (cell,(fixed,span)) in cells.into_iter().zip(specs){
                            let width=fixed.map(|w|w*scale).unwrap_or(rest*span/units.max(1.)).max(1.);
                            let mut cellflow=Flow::new(x,x+width,y);
                            walk(cell,&s,rules,anc,link,&mut cellflow,out,measure,images);cellflow.flush();
                            bottom=bottom.max(cellflow.y);x+=width;
                        }
                        inner.y=bottom;
                    }
                }else if matches!(s.display,Display::Flex|Display::Grid)&&!s.column_flow{
                    let items:Vec<_>=children.iter().filter(|n| match n{
                        Node::Text(t)=>!t.trim().is_empty(),
                        Node::Element{tag,attrs,..}=>{let cs=computed(tag,attrs,&s,rules,anc);cs.display!=Display::None&&!cs.positioned}
                    }).collect();
                    let space=(inner.right-inner.left).max(1.);
                    let cols=if s.display==Display::Grid{s.columns}else if s.wrap{items.len().min((space/180.).floor().max(1.) as usize).max(1)}else{items.len().clamp(1,12)};
                    let gap=s.gap.min(space/(cols.max(2) as f32*2.));
                    let cell=((space-gap*(cols-1) as f32)/cols as f32).max(1.);
                    for row in items.chunks(cols){
                        let mut bottom=inner.y;
                        let mut cursor=inner.left;
                        let widths:Vec<f32>=if s.display==Display::Flex{
                            let budget=(space-gap*(row.len().saturating_sub(1)) as f32).max(1.);
                            let specs:Vec<_>=row.iter().map(|child|{
                                if let Node::Element{tag,attrs,..}=child{
                                    let cs=computed(tag,attrs,&s,rules,anc);
                                    let text=text_content(child);
                                    let explicit=cs.flex_basis.or(cs.width).or(cs.width_percent.map(|p|p*budget));
                                    let compact=text.trim().chars().count()<28&&matches!(cs.display,Display::Inline|Display::Cell);
                                    let basis=explicit.or_else(||if compact{Some((measure(text.trim(),cs.size)+16.).clamp(20.,budget.max(20.)))}else{None});
                                    (basis,cs.flex_grow)
                                }else{(None,0.)}
                            }).collect();
                            let fixed:f32=specs.iter().filter_map(|(v,_)|*v).sum();
                            let free=specs.iter().filter(|(v,_)|v.is_none()).count();
                            let min_free=(free as f32*48.).min(budget*0.6);
                            let scale=if fixed>budget-min_free&&fixed>0.{(budget-min_free)/fixed}else{1.};
                            let remaining=(budget-fixed*scale).max(0.);
                            let grow:f32=specs.iter().map(|(v,g)|if *g>0.{*g}else if v.is_none(){1.}else{0.}).sum();
                            specs.iter().map(|(v,g)|{let weight=if *g>0.{*g}else if v.is_none(){1.}else{0.};(v.unwrap_or(0.)*scale+if grow>0.{remaining*weight/grow}else{0.}).max(1.)}).collect()
                        }else{vec![cell;row.len()]};
                        for (i,child) in row.iter().enumerate(){
                            let x=cursor;let cw=widths[i];cursor+=cw+gap;
                            let mut item=Flow::new(x,x+cw,inner.y);
                            walk(child,&s,rules,anc,link,&mut item,out,measure,images);
                            item.flush();bottom=bottom.max(item.y);
                        }
                        inner.y=bottom+gap;
                    }
                    if !items.is_empty(){inner.y-=gap;}
                }else{
                    for (i,child) in children.iter().enumerate(){
                        walk(child,&s,rules,anc,link,&mut inner,out,measure,images);
                        if s.display==Display::Flex&&s.column_flow&&i+1<children.len(){inner.flush();inner.y+=s.gap;}
                    }
                }
                inner.flush();let h=(inner.y-y+pad).max(s.height.unwrap_or(0.));
                if let Some(color)=s.bg{out.insert(index,Paint::Rect{x,y,w,h,color,radius:s.radius});}
                f.y=y+h+my;
            }else{for child in children{walk(child,&s,rules,anc,link,f,out,measure,images);}}
            anc.pop();
        }
    }
}
pub fn layout(root:&Node,rules:&[Rule],width:f32,measure:impl Fn(&str,f32)->f32)->Page { layout_images(root,rules,width,measure,&BTreeMap::new()) }
pub fn layout_images(root:&Node,rules:&[Rule],width:f32,measure:impl Fn(&str,f32)->f32,images:&BTreeMap<String,(u32,u32)>)->Page { layout_viewport(root,rules,width,720.,measure,images) }
pub fn layout_viewport(root:&Node,rules:&[Rule],width:f32,viewport_height:f32,measure:impl Fn(&str,f32)->f32,images:&BTreeMap<String,(u32,u32)>)->Page {
    let s=Style{display:Display::Block,color:[28,28,32,255],bg:None,size:16.,margin:0.,padding:0.,width:None,height:None,width_percent:None,max_width:None,gap:0.,columns:2,column_flow:false,wrap:false,line_height:None,radius:0.,margin_auto:false,margin_y:None,margin_x:None,viewport_w:width,viewport_h:viewport_height,max_height:None,underline:false,align_center:false,max_width_percent:None,height_auto:false,list_marker:true,font_base:16.,hidden:false,positioned:false,clipped:false,offscreen:false,vars:BTreeMap::new(),flex_grow:0.,flex_basis:None};
    let mut commands=vec![];let mut flow=Flow::new(0.,width.max(1.),0.);
    walk(root,&s,rules,&mut vec![],None,&mut flow,&mut commands,&measure,images);flow.flush();
    // HTML/body backgrounds propagate to the viewport rather than just a narrow content box.
    fn bg(n:&Node,parent:&Style,rules:&[Rule],anc:&mut Vec<(String,Attrs)>)->Option<Color>{
        if let Node::Element{tag,attrs,children}=n{
            let st=computed(tag,attrs,parent,rules,anc);
            if tag=="html" && st.bg.is_some(){return st.bg;}
            if tag=="body"{return st.bg;}
            if matches!(tag.as_str(),"#document"|"html"){
                anc.push((tag.clone(),attrs.clone()));
                let result=children.iter().find_map(|n|bg(n,&st,rules,anc));anc.pop();return result;
            }
        }None
    }
    if let Some(color)=bg(root,&s,rules,&mut vec![]){commands.insert(0,Paint::Rect{x:0.,y:0.,w:width,h:flow.y.max(viewport_height),color,radius:0.});}
    Page{commands,height:flow.y.max(1.)}
}
pub fn resource_urls(n:&Node,tag_name:&str,attribute:&str)->Vec<String>{
    fn visit(n:&Node,tag_name:&str,attribute:&str,out:&mut Vec<String>){
        if let Node::Element{tag,attrs,children}=n{
            if tag==tag_name && (tag!="link" || attrs.get("rel").is_some_and(|r|r.split_whitespace().any(|x|x.eq_ignore_ascii_case("stylesheet")))){
                if let Some(v)=attrs.get(attribute){if !out.contains(v)&&out.len()<64{out.push(v.clone());}}
            }
            for c in children{visit(c,tag_name,attribute,out);}
        }
    }
    let mut out=vec![];visit(n,tag_name,attribute,&mut out);out
}
pub fn combined_styles(n:&Node,external:&BTreeMap<String,String>)->Vec<Rule>{
    fn visit(n:&Node,external:&BTreeMap<String,String>,out:&mut Vec<Rule>){
        if out.len()>=6000{return;}
        if let Node::Element{tag,attrs,children}=n{
            if tag=="style"{out.extend(parse_css(&text_content(n)));}
            else if tag=="link"&&attrs.get("rel").is_some_and(|r|r.split_whitespace().any(|x|x.eq_ignore_ascii_case("stylesheet"))){
                if let Some(css)=attrs.get("href").and_then(|v|external.get(v)){out.extend(parse_css(css));}
            }else{for c in children{visit(c,external,out);}}
        }
    }
    let mut out=vec![];visit(n,external,&mut out);out.truncate(6000);out
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn cascade_relative_fonts_and_hidden_overlays(){
        let n=parse_html("<html><style>:root{--ink:#123456} div{font-size:200%}.small{font-size:125%;color:var(--ink)} #hide{visibility:hidden!important} #hide{visibility:visible} .popup{position:absolute}</style><div class='small'>Visible</div><p id='hide'>Hidden</p><div class='popup'>Overlay</div></html>");
        let p=layout(&n,&styles(&n),900.,|t,s|t.len() as f32*s/2.);
        assert!(p.commands.iter().any(|c|matches!(c,Paint::Text{text,size,color:[18,52,86,255],..} if text=="Visible"&&(*size-20.).abs()<0.1)));
        assert!(!p.commands.iter().any(|c|matches!(c,Paint::Text{text,..} if text=="Hidden"||text=="Overlay")));
    }
    #[test] fn long_words_wrap_and_attribute_selectors(){
        let n=parse_html("<style>p[data-kind='x']{color:red}</style><p data-kind='x'>abcdefghijklmno</p>");
        let p=layout(&n,&styles(&n),65.,|t,s|t.len() as f32*s/2.);
        assert!(p.commands.iter().filter(|c|matches!(c,Paint::Text{color:[255,0,0,255],..})).count()>1);
    }
    #[test] fn media_and_rules_after_nested_blocks(){
        let n=parse_html("<style>@media screen and (min-width: 700px){p{color:blue}} @media print{p{display:none}} div{background:#abc}</style><p>wide</p><div>box</div>");
        let p=layout(&n,&styles(&n),900.,|t,s|t.len() as f32*s/2.);
        assert!(p.commands.iter().any(|c|matches!(c,Paint::Text{text,color:[0,0,255,255],..} if text=="wide")));
        assert!(p.commands.iter().any(|c|matches!(c,Paint::Rect{color:[170,187,204,255],..})));
    }
    #[test] fn oversized_html_image_preserves_ratio(){
        let n=parse_html("<img src='logo.svg' width='1800' height='1800' style='max-width:100%'>");
        let p=layout_viewport(&n,&styles(&n),1600.,800.,|t,s|t.len() as f32*s/2.,&BTreeMap::from([("logo.svg".into(),(1024,1024))]));
        assert!(p.commands.iter().any(|c|matches!(c,Paint::Image{w,h,..} if *h<=520.&&(*w-*h).abs()<1.)));
    }
    #[test] fn tables_keep_cells_on_same_row(){
        let n=parse_html("<table width='85%' bgcolor='#ff6600'><tr><td width='40'>1.</td><td><a href='/a'>Article</a></td></tr></table>");
        let p=layout(&n,&styles(&n),1000.,|t,s|t.len() as f32*s/2.);
        let rank=p.commands.iter().find_map(|c|match c{Paint::Text{text,x,y,..} if text=="1."=>Some((*x,*y)),_=>None}).unwrap();
        let title=p.commands.iter().find_map(|c|match c{Paint::Text{text,x,y,..} if text=="Article"=>Some((*x,*y)),_=>None}).unwrap();
        assert_eq!(rank.1,title.1);assert!(title.0>rank.0+30.);
        assert!(p.commands.iter().any(|c|matches!(c,Paint::Rect{w,color:[255,102,0,255],..} if *w>840.&&*w<860.)));
    }
    #[test] fn select_hides_other_options_and_large_image_is_bounded(){
        let n=parse_html("<select><option>UK</option><option selected>France</option></select><img src='large.png'>");
        let p=layout_images(&n,&styles(&n),1600.,|t,s|t.len() as f32*s/2.,&BTreeMap::from([("large.png".into(),(1800,1800))]));
        assert!(p.commands.iter().any(|c|matches!(c,Paint::Control{label,..} if label=="France")));
        assert!(!p.commands.iter().any(|c|matches!(c,Paint::Text{text,..} if text=="UK")));
        assert!(p.commands.iter().any(|c|matches!(c,Paint::Image{w,h,..} if *w<=640.&&*h<=480.)));
    }
    #[test] fn example_style_viewport_and_omitted_tags(){
        let html="<html><head><title>Fixture</title><style>body{background:#eee;width:60vw;margin:15vh auto}h1{font-size:1.5em}a:link{color:#348}</style></head><body><h1>Example Domain</h1><p>Example text<p><a href='/more'>Learn more</a></body></html>";
        let n=parse_html(html);let p=layout_viewport(&n,&styles(&n),1000.,800.,|t,s|t.len() as f32*s/2.,&BTreeMap::new());
        assert!(matches!(p.commands[0],Paint::Rect{w:1000.,h:800.,color:[238,238,238,255],..}));
        assert!(p.commands.iter().any(|c|matches!(c,Paint::Text{text,x,y,..} if text=="Example"&&*x>=200.&&*y>=120.)));
        assert!(p.commands.iter().any(|c|matches!(c,Paint::Text{text,link:Some(l),color:[51,68,136,255],..} if text=="Learn"&&l=="/more")));
    }
    #[test] fn external_styles_in_document_order(){
        let n=parse_html("<link rel='stylesheet' href='x.css'><style>p{color:blue}</style><p>hello</p>");
        let ext=BTreeMap::from([("x.css".into(),"p{color:red}".into())]);
        let page=layout(&n,&combined_styles(&n,&ext),300.,|t,s|t.len() as f32*s/2.);
        assert!(page.commands.iter().any(|p|matches!(p,Paint::Text{color:[0,0,255,255],..})));
    }
    #[test] fn two_column_grid_and_image(){
        let n=parse_html("<div style='display:grid;grid-template-columns:repeat(2,1fr);gap:10px'><div>Left</div><div><img src='a.png' width='50'></div></div>");
        let images=BTreeMap::from([("a.png".into(),(100,60))]);
        let p=layout_images(&n,&styles(&n),300.,|t,s|t.len() as f32*s/2.,&images);
        assert!(p.commands.iter().any(|p|matches!(p,Paint::Image{x,w,h,..} if *x>140.&&*w==50.&&*h==30.)));
    }
    #[test] fn parser_entities_and_raw_script(){let n=parse_html("<title>Hi &amp; bye</title><p class='a'>Hello <a href='/x'>world</a></p><script>bad < text</script>");assert_eq!(title(&n).as_deref(),Some("Hi & bye"));assert!(!text_content(&n).contains("bad"));}
    #[test] fn css_cascade_and_link_layout(){let n=parse_html("<style>p{color:red}.a{color:#123456} #x{color:blue}</style><p class=a id=x><a href='/a' style='color:green'>hello</a></p>");let p=layout(&n,&styles(&n),300.,|t,s|t.len() as f32*s/2.);assert!(p.commands.iter().any(|c|matches!(c,Paint::Text{text,link:Some(l),color:[0,128,0,255],..} if text=="hello"&&l=="/a")));}
    #[test] fn block_background_and_wrap(){let n=parse_html("<div style='background:#abc;padding:4px'>one two three four five six</div>");let p=layout(&n,&styles(&n),65.,|t,s|t.len() as f32*s/2.);assert!(matches!(p.commands[0],Paint::Rect{color:[170,187,204,255],..}));assert!(p.height>40.);}
}
