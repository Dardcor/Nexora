#[cfg(windows)]
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || std::env::var_os("CARGO_FEATURE_DESKTOP").is_none()
    {
        return;
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set("ProductName", "Nexora");
    res.set("FileDescription", "Nexora");
    res.set("OriginalFilename", "nexora.exe");
    res.set("InternalName", "Nexora");
    res.set("CompanyName", "Dardcor");
    res.compile()
        .expect("Could not compile Nexora's Windows resources");
}

#[cfg(not(windows))]
fn main() {}
