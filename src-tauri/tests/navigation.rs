//! BD-002, "A Mac app, not a web page": the page never navigates away. The window loads only the app's own page: the
//! page built into the app, and in a development build the development server's page too.

use e6_code::navigation::is_app_page;
use tauri::Url;

/// The development server, as `build.devUrl` in tauri.conf.json names it.
const DEV_SERVER: &str = "http://localhost:1420";

fn url(text: &str) -> Url {
    Url::parse(text).unwrap_or_else(|err| panic!("{text} is not an address: {err}"))
}

#[test]
fn the_page_built_into_the_app_may_load_in_every_build() {
    for page in [
        "tauri://localhost",
        "tauri://localhost/",
        "tauri://localhost/index.html",
        "tauri://localhost/assets/index.js?v=1#top",
    ] {
        assert!(is_app_page(&url(page), None), "{page} was refused");
        assert!(
            is_app_page(&url(page), Some(&url(DEV_SERVER))),
            "{page} was refused in a development build"
        );
    }
}

#[test]
fn the_development_server_may_load_only_in_a_development_build() {
    let page = url("http://localhost:1420/");
    assert!(is_app_page(&page, Some(&url(DEV_SERVER))));
    assert!(!is_app_page(&page, None));
}

#[test]
fn every_other_address_is_refused() {
    for other in [
        "https://example.com/",
        "http://localhost:1421/",
        "https://localhost:1420/",
        "http://127.0.0.1:1420/",
        "tauri://example.com/",
        "tauri://localhost:8080/",
        "file:///Users/someone/notes.txt",
        "about:blank",
        "data:text/html,hello",
        "javascript:void(0)",
        "asset://localhost/notes.txt",
    ] {
        assert!(
            !is_app_page(&url(other), Some(&url(DEV_SERVER))),
            "{other} was allowed"
        );
        assert!(!is_app_page(&url(other), None), "{other} was allowed");
    }
}

#[test]
fn the_development_server_is_the_one_the_config_names() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json");
    let config: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(config["build"]["devUrl"], DEV_SERVER);
}
