use tauri::{
    Manager, Theme, Url, Wry,
    plugin::{self, TauriPlugin},
    window::Color,
};

// `env` from docs/design/decisions.md, in sRGB. The same two colors are in
// `apps/desktop/src/app.css`. M2-1 generates both from the tokens.
const ENV_DARK: Color = Color(3, 8, 15, 255);
const ENV_LIGHT: Color = Color(208, 223, 234, 255);

#[cfg(any(feature = "webdriver", feature = "bench"))]
mod apart;
#[cfg(feature = "bench")]
mod bench_build;
#[cfg(feature = "webdriver")]
mod test_build;

fn main() -> tauri::Result<()> {
    let builder = tauri::Builder::default();
    let context = tauri::generate_context!();
    #[cfg(feature = "webdriver")]
    let (builder, context) = test_build::prepare(builder, context)?;
    #[cfg(feature = "bench")]
    let (builder, context) = bench_build::prepare(builder, context)?;

    builder
        .plugin(keep_page_inside())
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
        .run(context)
}

/// Keeps the page inside the app (RNF-SEG-02). The CSP limits what the page loads, not
/// where it goes, and WebKit ignores the CSP directive `webrtc 'block'`.
///
/// Behind this plugin, `proxyUrl` in `tauri.conf.json` sends the page's connections to an
/// address where nothing listens, and every window needs that line. It stops what neither
/// the CSP nor the plugin sees, such as a preconnect. This machine's own addresses do not
/// go through it, so `just dev` works. WebRTC does not go through it either.
///
/// The script runs in every frame, because each one has its own `RTCPeerConnection`.
/// A frame whose address is blocked keeps an empty document where WebKit never runs it,
/// so code in the page can still take WebRTC from there. M2-6 closes that.
fn keep_page_inside() -> TauriPlugin<Wry> {
    plugin::Builder::new("keep-page-inside")
        .on_navigation(|webview, url| {
            let dev_url = webview.config().build.dev_url.as_ref();
            is_own_page(url, dev_url.filter(|_| tauri::is_dev()))
        })
        .js_init_script_on_all_frames(
            "for (const name of ['RTCPeerConnection', 'webkitRTCPeerConnection'])
               Object.defineProperty(window, name, {
                 value: undefined, configurable: false, writable: false,
               });",
        )
        .build()
}

/// `dev_url` is the page of `just dev`. Without it, the page is the one inside the app,
/// at the address Tauri uses on macOS. Windows has another: `http://tauri.localhost`.
///
/// `Url::origin` does not work here: it is never equal for `tauri:`, and a `blob:` has
/// the origin of the page that made it.
fn is_own_page(url: &Url, dev_url: Option<&Url>) -> bool {
    let own = match dev_url {
        Some(dev_url) => (dev_url.scheme(), dev_url.host_str(), dev_url.port()),
        None => ("tauri", Some("localhost"), None),
    };
    (url.scheme(), url.host_str(), url.port()) == own
}

/// RNF-SEG-02: only the app's own page is accepted.
#[cfg(test)]
mod tests {
    use super::is_own_page;
    use tauri::Url;

    const DEV_URL: &str = "http://localhost:1420";

    fn accepted<'a>(urls: &[&'a str], dev_url: Option<&str>) -> Vec<&'a str> {
        let dev_url = dev_url.map(|url| Url::parse(url).unwrap());
        let own = |url: &&str| is_own_page(&Url::parse(url).unwrap(), dev_url.as_ref());
        urls.iter().copied().filter(own).collect()
    }

    #[test]
    fn rnf_seg_02_accepts_the_page_inside_the_app() {
        let own = ["tauri://localhost", "tauri://localhost/index.html?a=b#c"];
        assert_eq!(accepted(&own, None), own);
    }

    #[test]
    fn rnf_seg_02_accepts_the_page_of_just_dev() {
        let own = ["http://localhost:1420/", "http://localhost:1420/a?b#c"];
        assert_eq!(accepted(&own, Some(DEV_URL)), own);
    }

    #[test]
    fn rnf_seg_02_refuses_everything_else() {
        let others = [
            "https://example.com/",
            "http://localhost:1421/",
            "http://127.0.0.1:1420/",
            "https://localhost:1420/",
            "http://localhost:1420@example.com/",
            "tauri://example.com/",
            "tauri://localhost@example.com/",
            "tauri://localhost:1420/",
            "tauri:localhost",
            "file:///etc/hosts",
            "data:text/html,x",
            "blob:tauri://localhost/x",
            "blob:http://localhost:1420/x",
            "about:blank",
        ];
        assert_eq!(accepted(&others, None), [""; 0]);
        assert_eq!(accepted(&others, Some(DEV_URL)), [""; 0]);
    }

    #[test]
    fn rnf_seg_02_accepts_only_the_page_in_use() {
        assert_eq!(accepted(&[DEV_URL], None), [""; 0]);
        assert_eq!(accepted(&["tauri://localhost"], Some(DEV_URL)), [""; 0]);
    }
}
