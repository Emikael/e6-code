//! The core's own plugin. It keeps the window on the app's own page (BD-002, "A Mac app, not a web page"). It marks the
//! page for Reduce Transparency before the page's own scripts run, so the first frame already follows the setting,
//! and marks it again each time the setting changes while the app runs (BD-002, "Reduce Transparency").

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, Runtime, Url};

use crate::{MAIN_WINDOW, navigation, transparency};

/// Calls the function it is given with Reduce Transparency's new value each time the setting changes, until the app
/// quits.
pub type FollowTransparency = Box<dyn FnOnce(Box<dyn Fn(bool) + Send>) + Send>;

/// What the plugin needs from this build and this Mac.
pub struct Shell {
    /// The development server's address, the config's `build.devUrl`.
    pub dev_url: Option<Url>,
    /// Whether this is a development build. Only a development build loads the development server's page.
    pub development_build: bool,
    /// Whether Reduce Transparency is on as the app starts.
    pub reduced_transparency: bool,
    pub follow_transparency: FollowTransparency,
}

impl Shell {
    /// The shell of this build: a development build only when it is a debug build, with Reduce Transparency as
    /// `reduced_now` reports it at start, and its changes from `follow_changes`.
    pub fn of_this_build(
        dev_url: Option<Url>,
        reduced_now: impl FnOnce() -> bool,
        follow_changes: impl FnOnce(Box<dyn Fn(bool) + Send>) + Send + 'static,
    ) -> Shell {
        Shell {
            dev_url,
            development_build: cfg!(debug_assertions),
            reduced_transparency: reduced_now(),
            follow_transparency: Box::new(follow_changes),
        }
    }
}

pub fn plugin<R: Runtime>(shell: Shell) -> TauriPlugin<R> {
    let Shell {
        dev_url,
        development_build,
        reduced_transparency,
        follow_transparency,
    } = shell;
    let dev_server = dev_url.filter(|_| development_build);
    tauri::plugin::Builder::new("e6-shell")
        .js_init_script(transparency::transparency_script(reduced_transparency))
        .on_navigation(move |_, url| {
            let allowed = navigation::is_app_page(url, dev_server.as_ref());
            if !allowed {
                eprintln!("E6 Code kept its page and did not load another address");
            }
            allowed
        })
        .setup(move |app, _| {
            let app = app.clone();
            follow_transparency(Box::new(move |reduced| mark_page(&app, reduced)));
            Ok(())
        })
        .build()
}

/// Marks the page for Reduce Transparency's new value.
fn mark_page<R: Runtime>(app: &AppHandle<R>, reduced: bool) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if let Err(err) = window.eval(transparency::transparency_script(reduced)) {
        eprintln!("E6 Code could not follow the Reduce Transparency setting: {err}");
    }
}
