use embed_manifest::embed_manifest;
use embed_manifest::new_manifest;

fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_manifest(new_manifest("BioTomateDE.LibGM.WinGUI")).expect("unable to embed manifest");
        winresource::WindowsResource::new()
            .set_icon("icon.ico") // embedded as resource ID 1
            .compile()
            .expect("unable to embed icon");
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=icon.ico");
}
