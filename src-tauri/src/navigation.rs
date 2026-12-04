//! Keeps the window on the app's own page (BD-002, "A Mac app, not a web page"): the page never navigates away, so a
//! link, a script or a dropped address can't replace it.

use tauri::Url;

/// Whether the window may load an address: the page built into the app, which macOS builds serve at
/// `tauri://localhost`, or the development server's page (`dev_server`, the `build.devUrl` of a development build).
/// A release build passes no development server, so it loads only the built-in page.
pub fn is_app_page(url: &Url, dev_server: Option<&Url>) -> bool {
    let built_in =
        url.scheme() == "tauri" && url.host_str() == Some("localhost") && url.port().is_none();
    // Only http and https addresses have an origin that can equal another's.
    built_in || dev_server.is_some_and(|server| url.origin() == server.origin())
}
