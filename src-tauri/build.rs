include!("commands.rs");

fn main() {
    println!("cargo:rerun-if-changed=commands.rs");
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("could not run the Tauri build");
}
