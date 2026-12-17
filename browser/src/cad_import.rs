// Offline mesh import. Source paths and material libraries are never followed.
pub const MAX_TRIANGLES: usize = 120_000;
pub const MAX_FILE: usize = 32 * 1024 * 1024;
const MAX_VERTICES: usize = 1_000_000;
const MAX_POLYGON: usize = 256;
type Point = [f64; 3];
type Res<T> = Result<T, String>;
fn fail<T>(msg: &str) -> Res<T> { Err(msg.into()) }
fn number(s: &str) -> Res<f64> { s.parse::<f64>().map_err(|_| "Invalid mesh number.".into()).and_then(|x| if x.is_finite() { Ok(x) } else { fail("Mesh contains a non-finite coordinate.") }) }
fn index(s: &str) -> Res<usize> { s.parse().map_err(|_| "Invalid mesh index.".into()) }
fn checked_point(p: Point) -> Res<Point> {
    if p.iter().any(|x| !x.is_finite() || x.abs() > 1e7) { return fail("Mesh coordinates are invalid or outside the supported range."); }
    Ok(p.map(|x| x as f32 as f64))
}
fn point<'a>(mut it: impl Iterator<Item = &'a str>) -> Res<Point> {
    let mut p = [0.0; 3];
    for x in &mut p { *x = number(it.next().ok_or("Incomplete mesh vertex.")?)?; }
    checked_point(p)
}
fn cross(a: Point,b: Point,c: Point) -> Point {
    let [x,y,z] = std::array::from_fn(|i| b[i]-a[i]);
    let [u,v,w] = std::array::from_fn(|i| c[i]-a[i]);
    [y*w-z*v,z*u-x*w,x*v-y*u]
}
struct Mesh { bytes: Vec<u8>, count: usize }
impl Mesh {
    fn new() -> Self { let mut bytes=vec![0;84]; let h=b"Velocity CAD | millimetres";bytes[..h.len()].copy_from_slice(h); Self { bytes,count:0 } }
    fn triangle(&mut self,a:Point,b:Point,c:Point)->Res<()> {
        let n=cross(a,b,c);let len=n.iter().map(|v|v*v).sum::<f64>().sqrt();
        if len==0.0 {return Ok(());}
        if self.count>=MAX_TRIANGLES {return fail("Mesh exceeds 120,000 triangles. Reduce the mesh in its original application first.");}
        for x in n.map(|v|v/len).into_iter().chain(a).chain(b).chain(c) {self.bytes.extend_from_slice(&(x as f32).to_le_bytes());}
        self.bytes.extend_from_slice(&[0,0]);self.count+=1;Ok(())
    }
    fn polygon(&mut self, mut p:Vec<Point>)->Res<()> {
        p.dedup();if p.first()==p.last(){p.pop();}
        if p.len()<3{return Ok(());}
        if p.len()>MAX_POLYGON{return fail("Mesh face exceeds 256 corners. Triangulate it before importing.");}
        if p.len()==3{return self.triangle(p[0],p[1],p[2]);}
        // Project to the dominant plane, then ear-clip: unlike a fan, this
        // preserves the boundary of concave OBJ/OFF/PLY polygons.
        let mut n=[0.0;3];
        for i in 0..p.len(){let a=p[i];let b=p[(i+1)%p.len()];let c=cross([0.;3],a,b);for j in 0..3{n[j]+=c[j];}}
        let axis=(0..3).max_by(|&a,&b|n[a].abs().total_cmp(&n[b].abs())).unwrap();
        if n[axis]==0.0 {return fail("Mesh has a degenerate or self-intersecting polygon. Triangulate it first.");}
        let q:Vec<[f64;2]>=p.iter().map(|v|[v[(axis+1)%3],v[(axis+2)%3]]).collect();
        let orient=n[axis].signum();
        let turn=|a:usize,b:usize,c:usize|{let a=q[a];let b=q[b];let c=q[c];orient*((b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]))};
        let mut ring:Vec<usize>=(0..p.len()).collect();
        while ring.len()>3 {
            let mut found=false;
            for i in 0..ring.len(){
                let a=ring[(i+ring.len()-1)%ring.len()];let b=ring[i];let c=ring[(i+1)%ring.len()];
                let area=turn(a,b,c);
                if area==0.0{ring.remove(i);found=true;break;}
                if area<0.0{continue;}
                if ring.iter().any(|&d|d!=a&&d!=b&&d!=c&&turn(a,b,d)>=0.0&&turn(b,c,d)>=0.0&&turn(c,a,d)>=0.0){continue;}
                self.triangle(p[a],p[b],p[c])?;ring.remove(i);found=true;break;
            }
            if !found{return fail("Could not triangulate a mesh face. Triangulate it in the source application.");}
        }
        self.triangle(p[ring[0]],p[ring[1]],p[ring[2]])
    }
    fn finish(mut self)->Res<Vec<u8>>{
        if self.count==0{return fail("The file contains no usable mesh faces.");}
        self.bytes[80..84].copy_from_slice(&(self.count as u32).to_le_bytes());Ok(self.bytes)
    }
}
fn text(bytes:&[u8])->Res<&str>{std::str::from_utf8(bytes).map(|s|s.trim_start_matches('\u{feff}')).map_err(|_|"Invalid text mesh encoding.".into())}
fn obj(bytes:&[u8],mesh:&mut Mesh)->Res<()>{
    let mut vertices=Vec::new();
    for line in text(bytes)?.lines(){
        let mut t=line.split('#').next().unwrap_or("").split_whitespace();
        match t.next(){
            Some("v")=>{if vertices.len()>=MAX_VERTICES{return fail("Too many mesh vertices.");}vertices.push(point(t)?);}
            Some("f")=>{
                let mut p=Vec::new();
                for token in t {
                    if p.len()>=MAX_POLYGON{return fail("OBJ face exceeds 256 corners. Triangulate it first.");}
                    let i=token.split('/').next().unwrap_or("").parse::<i64>().map_err(|_|"Invalid OBJ face index.")?;
                    let k=if i<0{(vertices.len() as i64).checked_add(i)}else{i.checked_sub(1)}.ok_or("Invalid OBJ face index.")?;
                    p.push(*vertices.get(usize::try_from(k).map_err(|_|"Invalid OBJ face index.")?).ok_or("OBJ face references a missing vertex.")?);
                }
                if p.len()<3{return fail("Incomplete OBJ face.");}mesh.polygon(p)?;
            }
            _=>{} // material libraries, textures, lines and metadata are not accessed
        }
    }Ok(())
}
fn stl(bytes:&[u8],mesh:&mut Mesh)->Res<()>{
    if bytes.len()>=84 {
        let count=u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
        if count.checked_mul(50).and_then(|x|x.checked_add(84))==Some(bytes.len()){
            if count>MAX_TRIANGLES{return fail("Mesh exceeds 120,000 triangles. Reduce it before importing.");}
            for t in bytes[84..].chunks_exact(50){
                let read=|k:usize|f32::from_le_bytes(t[k..k+4].try_into().unwrap()) as f64;
                let p=|k:usize|checked_point([read(k),read(k+4),read(k+8)]);
                mesh.triangle(p(12)?,p(24)?,p(36)?)?;
            }return Ok(());
        }
    }
    // ASCII STL, including files with multiple solid blocks.
    let mut face=Vec::new();let mut active=false;let mut loop_open=false;
    for line in text(bytes)?.lines(){
        let mut t=line.split_whitespace();
        match t.next(){
            Some("facet") if !active=>{active=true;face.clear();}
            Some("outer") if active&&!loop_open&&t.next()==Some("loop")=>{loop_open=true;}
            Some("vertex") if active&&loop_open=>{if face.len()>=3{return fail("Invalid ASCII STL triangle.");}face.push(point(t)?);}
            Some("endloop") if loop_open=>{loop_open=false;}
            Some("endfacet") if active&&!loop_open&&face.len()==3=>{mesh.triangle(face[0],face[1],face[2])?;active=false;}
            Some("solid"|"endsolid") if !active=>{}
            None=>{}
            _=>return fail("Invalid or truncated STL file."),
        }
    }
    if active||loop_open{return fail("Truncated ASCII STL file.");}Ok(())
}
fn off(bytes:&[u8],mesh:&mut Mesh)->Res<()>{
    let mut t=text(bytes)?.lines().flat_map(|l|l.split('#').next().unwrap_or("").split_whitespace());
    if t.next()!=Some("OFF"){return fail("Choose an ASCII OFF mesh.");}
    let n=index(t.next().ok_or("Missing OFF vertex count.")?)?;
    let f=index(t.next().ok_or("Missing OFF face count.")?)?;
    let _=index(t.next().ok_or("Missing OFF edge count.")?)?;
    if n>MAX_VERTICES||f>MAX_TRIANGLES{return fail("OFF mesh exceeds import limits.");}
    let mut vertices=Vec::with_capacity(n);
    for _ in 0..n{vertices.push(point((&mut t).take(3))?);}
    for _ in 0..f{
        let k=index(t.next().ok_or("Missing OFF face.")?)?;
        if !(3..=MAX_POLYGON).contains(&k){return fail("Invalid OFF polygon size.");}
        let mut p=Vec::with_capacity(k);
        for _ in 0..k{p.push(*vertices.get(index(t.next().ok_or("Missing OFF index.")?)?).ok_or("OFF face references a missing vertex.")?);}
        mesh.polygon(p)?;
    }Ok(())
}
#[derive(Clone,Copy)]
enum Scalar { I8,U8,I16,U16,I32,U32,F32,F64 }
impl Scalar {
    fn parse(s:&str)->Res<Self>{Ok(match s{"char"|"int8"=>Self::I8,"uchar"|"uint8"=>Self::U8,"short"|"int16"=>Self::I16,"ushort"|"uint16"=>Self::U16,"int"|"int32"=>Self::I32,"uint"|"uint32"=>Self::U32,"float"|"float32"=>Self::F32,"double"|"float64"=>Self::F64,_=>return fail("Unsupported PLY property type.")})}
    fn size(self)->usize{match self{Self::I8|Self::U8=>1,Self::I16|Self::U16=>2,Self::I32|Self::U32|Self::F32=>4,Self::F64=>8}}
}
enum Prop{ Scalar(Scalar,String),List(Scalar,Scalar,String) }
struct Element{name:String,count:usize,props:Vec<Prop>}
enum Data<'a>{Ascii(std::str::SplitWhitespace<'a>),Binary(&'a [u8],bool)}
impl Data<'_>{
    fn scalar(&mut self,ty:Scalar)->Res<f64>{
        match self{
            Self::Ascii(t)=>number(t.next().ok_or("Truncated PLY data.")?),
            Self::Binary(bytes,little)=>{
                let n=ty.size();if bytes.len()<n{return fail("Truncated binary PLY data.");}
                let mut a=[0u8;8];a[..n].copy_from_slice(&bytes[..n]);*bytes=&bytes[n..];if !*little{a[..n].reverse();}
                Ok(match ty{Scalar::I8=>a[0] as i8 as f64,Scalar::U8=>a[0] as f64,Scalar::I16=>i16::from_le_bytes(a[..2].try_into().unwrap()) as f64,Scalar::U16=>u16::from_le_bytes(a[..2].try_into().unwrap()) as f64,Scalar::I32=>i32::from_le_bytes(a[..4].try_into().unwrap()) as f64,Scalar::U32=>u32::from_le_bytes(a[..4].try_into().unwrap()) as f64,Scalar::F32=>f32::from_le_bytes(a[..4].try_into().unwrap()) as f64,Scalar::F64=>f64::from_le_bytes(a)})
            }
        }
    }
    fn integer(&mut self,ty:Scalar,max:usize)->Res<usize>{let x=self.scalar(ty)?;if !x.is_finite()||x<0.0||x.fract()!=0.0||x>max as f64{return fail("Invalid PLY list size or index.");}Ok(x as usize)}
}
fn ply(bytes:&[u8],mesh:&mut Mesh)->Res<()>{
    let mut elements:Vec<Element>=Vec::new();let mut format=None;let mut offset=0;let mut ended=false;
    for raw in bytes.split_inclusive(|b|*b==b'\n'){
        offset+=raw.len();if offset>65536{return fail("PLY header exceeds 64 KB.");}
        let mut t=text(raw)?.split_whitespace();
        match t.next(){
            Some("ply") if offset==raw.len()=>{}
            Some("format")=>{format=Some(t.next().ok_or("Missing PLY format.")?.to_owned());if t.next()!=Some("1.0"){return fail("Unsupported PLY version.");}}
            Some("element")=>{
                if elements.len()>=32{return fail("Too many PLY elements.");}
                let name=t.next().ok_or("Invalid PLY element.")?.to_owned();
                let count=index(t.next().ok_or("Invalid PLY count.")?)?;
                if count>MAX_VERTICES||name=="face"&&count>MAX_TRIANGLES{return fail("PLY mesh exceeds import limits.");}
                elements.push(Element{name,count,props:Vec::new()});
            }
            Some("property")=>{
                let e=elements.last_mut().ok_or("PLY property without an element.")?;
                if e.props.len()>=64{return fail("Too many PLY properties.");}
                let kind=t.next().ok_or("Invalid PLY property.")?;
                let mut next=||t.next().ok_or("Invalid PLY property.".to_owned());
                if kind=="list"{let a=Scalar::parse(next()?)?;let b=Scalar::parse(next()?)?;e.props.push(Prop::List(a,b,next()?.to_owned()));}
                else{e.props.push(Prop::Scalar(Scalar::parse(kind)?,next()?.to_owned()));}
            }
            Some("comment"|"obj_info")|None=>{}
            Some("end_header")=>{ended=true;break;}
            _=>return fail("Invalid PLY header."),
        }
    }
    if !ended||!bytes.starts_with(b"ply"){return fail("Missing PLY header.");}
    if elements.iter().map(|e|e.count).sum::<usize>()>MAX_VERTICES+MAX_TRIANGLES{return fail("Too many PLY records.");}
    let mut data=match format.as_deref(){
        Some("ascii")=>Data::Ascii(text(&bytes[offset..])?.split_whitespace()),
        Some("binary_little_endian")=>Data::Binary(&bytes[offset..],true),
        Some("binary_big_endian")=>Data::Binary(&bytes[offset..],false),
        _=>return fail("Unsupported PLY encoding."),
    };
    let mut vertices=Vec::new();
    for e in elements{
        if e.name=="vertex"&&!["x","y","z"].iter().all(|axis|e.props.iter().any(|p|matches!(p,Prop::Scalar(_,n) if n.as_str()==*axis))){return fail("PLY vertices require X, Y and Z coordinates.");}
        for _ in 0..e.count{
            let mut p=[0.;3];let mut face=None;
            for prop in &e.props{
                match prop{
                    Prop::Scalar(ty,n)=>{let x=data.scalar(*ty)?;if e.name=="vertex"{if let Some(i)=["x","y","z"].iter().position(|a|*a==n.as_str()){p[i]=x;}}}
                    Prop::List(count,ty,n)=>{
                        let size=data.integer(*count,4096)?;
                        if e.name=="face"&&(n=="vertex_indices"||n=="vertex_index"){
                            if !(3..=MAX_POLYGON).contains(&size){return fail("Invalid PLY polygon size.");}
                            let mut points=Vec::with_capacity(size);
                            for _ in 0..size{points.push(*vertices.get(data.integer(*ty,MAX_VERTICES)?).ok_or("PLY face references a missing vertex.")?);}
                            face=Some(points);
                        }else{for _ in 0..size{data.scalar(*ty)?;}}
                    }
                }
            }
            if e.name=="vertex"{vertices.push(checked_point(p)?);}
            if e.name=="face"{mesh.polygon(face.ok_or("Missing PLY face indices.")?)?;}
        }
    }Ok(())
}
pub fn import(ext:&str,bytes:&[u8])->Res<Vec<u8>>{
    if bytes.len()>MAX_FILE{return fail("Mesh file exceeds 32 MB.");}
    let mut mesh=Mesh::new();
    match ext{"obj"=>obj(bytes,&mut mesh)?,"stl"=>stl(bytes,&mut mesh)?,"off"=>off(bytes,&mut mesh)?,"ply"=>ply(bytes,&mut mesh)?,_=>return fail("Unsupported mesh file. Choose OBJ, STL, PLY or OFF.")}
    mesh.finish()
}

#[cfg(test)]
mod tests{
    use super::*;
    fn count(bytes:&[u8])->u32{u32::from_le_bytes(bytes[80..84].try_into().unwrap())}
    #[test]fn obj_concave_negative_indices(){
        let data=b"v 0 0 0\nv 4 0 0\nv 4 4 0\nv 2 2 0\nv 0 4 0\nf -5/1 -4/2 -3/3 -2/4 -1/5\nmtllib ../../secret";
        let b=import("obj",data).unwrap();assert_eq!(count(&b),3);
        let area:f64=b[84..].chunks_exact(50).map(|t|{let p=|k|std::array::from_fn(|i|f32::from_le_bytes(t[k+i*4..k+i*4+4].try_into().unwrap()) as f64);cross(p(12),p(24),p(36))[2]/2.}).sum();
        assert_eq!(area,12.);
        assert!(import("obj",b"v 1 2 3\nf 1 2 3").is_err());
    }
    #[test]fn stl_ascii_and_binary(){
        let a=import("stl",b"solid one\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid one").unwrap();
        assert_eq!(count(&a),1);assert_eq!(import("stl",&a).unwrap(),a);
        assert!(import("stl",&a[..a.len()-1]).is_err());
    }
    #[test]fn off_and_ply(){
        let off=import("off",b"OFF\n4 1 0\n0 0 0\n2 0 0\n2 2 0\n0 2 0\n4 0 1 2 3").unwrap();
        assert_eq!(count(&off),2);
        let h="ply\nformat ascii 1.0\nelement vertex 3\nproperty float x\nproperty float y\nproperty float z\nelement face 1\nproperty list uchar int vertex_indices\nend_header\n";
        assert_eq!(count(&import("ply",format!("{h}0 0 0\n1 0 0\n0 1 0\n3 0 1 2\n").as_bytes()).unwrap()),1);
        for little in [true,false]{
            let mut b=h.replace("ascii",if little{"binary_little_endian"}else{"binary_big_endian"}).into_bytes();
            for x in [0f32,0.,0.,1.,0.,0.,0.,1.,0.]{b.extend_from_slice(&if little{x.to_le_bytes()}else{x.to_be_bytes()});}
            b.push(3);for x in [0i32,1,2]{b.extend_from_slice(&if little{x.to_le_bytes()}else{x.to_be_bytes()});}
            assert_eq!(count(&import("ply",&b).unwrap()),1);
        }
    }
}
