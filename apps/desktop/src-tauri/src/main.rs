use tauri::{Manager, Theme, window::Color};

// `env` from docs/design/decisions.md, in sRGB. The same two colors are in
// `apps/desktop/src/app.css`. M2-1 generates both from the tokens.
const ENV_DARK: Color = Color(3, 8, 15, 255);
const ENV_LIGHT: Color = Color(208, 223, 234, 255);

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            let window = app.get_webview_window("main").ok_or("no main window")?;
            let env = match window.theme()? {
                Theme::Dark => ENV_DARK,
                _ => ENV_LIGHT,
            };
            window.set_background_color(Some(env))?;
            window.show()?;
            Ok(())
        })
        .run(tauri::generate_context!())
}
