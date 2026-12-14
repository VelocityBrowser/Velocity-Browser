fn main() {
    // CI snapshots real site favicon PNGs. Local/offline builds use visited-site
    // favicons when the optional snapshot is unavailable.
    println!("cargo:rerun-if-changed=assets/site-icons.json");
    let icons=std::fs::read_to_string("assets/site-icons.json").unwrap_or_else(|_|"{}".into());
    let out=std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    std::fs::write(out.join("site-icons.json"),icons).expect("embed site favicon snapshot");
    println!("cargo:rerun-if-changed=PUBLIC-VERSION");
    let public=include_str!("PUBLIC-VERSION").trim();
    let pieces:Vec<_>=public.split('.').collect();
    assert!((2..=3).contains(&pieces.len()) && pieces.iter().all(|p| !p.is_empty() && p.bytes().all(|b|b.is_ascii_digit()) && (p.len()==1||!p.starts_with('0')) && p.parse::<u32>().is_ok()),"Invalid public version");
    println!("cargo:rustc-env=VELOCITY_PUBLIC_VERSION={public}");
    println!("cargo:rerun-if-changed=assets/velocity.ico");
    println!("cargo:rerun-if-changed=assets/velocity.rgba");
    println!("cargo:rerun-if-changed=assets/velocity.png");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon_with_id("assets/velocity.ico", "1");
        resource.set("ProductName", "Velocity Browser");
        resource.set("ProductVersion", public);
        resource.set("FileDescription", "Velocity Browser");
        resource.compile().expect("compile Windows icon resource");
    }
}
