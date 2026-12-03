fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("E6 Code failed to start");
}
