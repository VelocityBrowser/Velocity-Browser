fn main() {
    println!("cargo:rerun-if-changed=assets/velocity.ico");
    println!("cargo:rerun-if-changed=assets/velocity.rgba");
    println!("cargo:rerun-if-changed=assets/velocity.png");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/velocity.ico");
        resource.set("ProductName", "Velocity Browser");
        resource.set("FileDescription", "Velocity Browser");
        resource.compile().expect("compile Windows icon resource");
    }
}
