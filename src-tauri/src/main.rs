fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("could not set up the E6 Code window and event loop");
}
