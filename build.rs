use std::fs;

fn main() {
    println!("cargo:rerun-if-changed=VERSION");
    println!("cargo:rerun-if-changed=assets/parcora.ico");
    let version = fs::read_to_string("VERSION").unwrap_or_else(|_| "0.0.0".into());
    let version = version.trim();
    println!("cargo:rustc-env=PARCORA_VERSION={version}");

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/parcora.ico");
        res.set("ProductName", "Parcora");
        res.set("FileDescription", "Parcora - Gestion de parc de véhicules");
        res.set("ProductVersion", version);
        res.set("FileVersion", version);
        let _ = res.compile();
    }
}
