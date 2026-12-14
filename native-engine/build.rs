fn main(){
    println!("cargo:rerun-if-changed=../browser/assets/velocity.ico");
    #[cfg(windows)]{
        let mut res=winresource::WindowsResource::new();
        res.set_icon("../browser/assets/velocity.ico");
        res.set("FileDescription","Velocity Native Engine");
        res.set("ProductName","Velocity");
        res.compile().expect("Windows resource compilation failed");
    }
}
