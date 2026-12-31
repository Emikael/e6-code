//! What the test build does differently (RNF-SEG-02). Everything else is the app people use.

use std::{env, io, num::NonZero, process, thread};

use tauri::{
    Builder, Context, Url, Wry,
    utils::config::{OnNewWindow, WindowConfig},
};

#[cfg(not(debug_assertions))]
compile_error!("`webdriver` lets other programs drive the app: never in a release build");

/// `proxyUrl` in `tauri.conf.json`, as `Url` writes it.
const DEAD_PROXY: &str = "http://127.0.0.1:9/";

/// Adds the WebDriver server, which opens only when `TAURI_WEBDRIVER_PORT` is set, and
/// keeps the app away from the data of the one people use.
///
/// `E6_TEST_LISTENER` is the port where the test sees what reaches the proxy. With it, the
/// app also ends when its standard input closes, so it never outlives the test.
pub fn prepare(
    builder: Builder<Wry>,
    mut context: Context<Wry>,
) -> tauri::Result<(Builder<Wry>, Context<Wry>)> {
    let listener = listener_port()?;
    let config = context.config_mut();
    config.identifier = "com.e6code.test".into();
    for window in &mut config.app.windows {
        // The server takes the place of the UI delegate, so the test cannot see a new window.
        if window.on_new_window != OnNewWindow::Deny {
            return Err(io::Error::other(format!(
                "window {:?} may open others: `onNewWindow` in tauri.conf.json",
                window.label
            ))
            .into());
        }
        window.incognito = true;
        window.focus = false;
        if let Some(port) = listener {
            move_dead_proxy(window, port)?;
        }
    }
    if listener.is_some() {
        thread::spawn(|| {
            // An error also means that nobody holds the other end.
            let _ = io::copy(&mut io::stdin(), &mut io::sink());
            process::exit(0);
        });
    }
    let builder = builder
        // With `focus` above, the person keeps typing where they were.
        .activate_ignoring_other_apps(false)
        .plugin(tauri_plugin_wdio_webdriver::init());
    Ok((builder, context))
}

fn listener_port() -> io::Result<Option<NonZero<u16>>> {
    let Some(value) = env::var_os("E6_TEST_LISTENER") else {
        return Ok(None);
    };
    match value.to_str().and_then(|port| port.parse().ok()) {
        Some(port) => Ok(Some(port)),
        None => Err(io::Error::other(format!(
            "E6_TEST_LISTENER must be a port, not {value:?}"
        ))),
    }
}

/// A window with no proxy, or with another one, stays as it is: the test must notice it.
fn move_dead_proxy(window: &mut WindowConfig, port: NonZero<u16>) -> tauri::Result<()> {
    if let Some(proxy) = &mut window.proxy_url
        && proxy.as_str() == DEAD_PROXY
    {
        *proxy =
            Url::parse(&format!("http://127.0.0.1:{port}")).map_err(tauri::Error::InvalidUrl)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{DEAD_PROXY, move_dead_proxy};
    use std::num::NonZero;
    use tauri::{Url, utils::config::WindowConfig};

    #[test]
    fn rnf_seg_02_only_the_dead_proxy_moves_to_the_listener() {
        let moved = |proxy: Option<&str>| {
            let mut window = WindowConfig {
                proxy_url: proxy.map(|url| Url::parse(url).unwrap()),
                ..Default::default()
            };
            move_dead_proxy(&mut window, NonZero::new(4445).unwrap()).unwrap();
            window.proxy_url.map(String::from)
        };
        assert_eq!(moved(Some(DEAD_PROXY)).unwrap(), "http://127.0.0.1:4445/");
        assert_eq!(moved(None), None);
        let other = "http://example.com:9/";
        assert_eq!(moved(Some(other)).unwrap(), other);
    }
}
