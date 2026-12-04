//! The core's own plugin, as the app installs it (BD-002, "A Mac app, not a web page" and "Reduce Transparency"): the
//! window stays on the app's own page, the page is marked for Reduce Transparency before its own scripts run, and the
//! plugin follows the setting while the app runs. The checks call the plugin's hooks the way Tauri does, on Tauri's
//! mock app.

use std::sync::{Arc, Mutex};

use e6_code::shell::{self, Shell};
use e6_code::transparency::transparency_script;
use tauri::plugin::{Plugin, TauriPlugin};
use tauri::test::{MockRuntime, mock_app, mock_builder, mock_context, noop_assets};
use tauri::{Url, WebviewUrl, WebviewWindowBuilder};

/// The development server's address, as `build.devUrl` gives it.
const DEV_SERVER: &str = "http://localhost:1420/";

fn url(address: &str) -> Url {
    Url::parse(address).unwrap_or_else(|err| panic!("{address} isn't an address: {err}"))
}

/// The shell of a build whose config has the development server's address, with Reduce Transparency as given and a
/// follower that does nothing.
fn shell(development_build: bool, reduced_transparency: bool) -> Shell {
    Shell {
        dev_url: Some(url(DEV_SERVER)),
        development_build,
        reduced_transparency,
        follow_transparency: Box::new(|_| {}),
    }
}

/// Whether the plugin lets the app's window load the address.
fn loads(plugin: &mut TauriPlugin<MockRuntime>, address: &str) -> bool {
    let app = mock_app();
    let window = WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("the mock window doesn't build");
    plugin.on_navigation(window.as_ref(), &url(address))
}

#[test]
fn a_release_build_refuses_the_development_servers_page() {
    let mut plugin = shell::plugin(shell(false, false));
    assert!(
        !loads(&mut plugin, DEV_SERVER),
        "a release build loads the development server's page"
    );
}

#[test]
fn a_development_build_loads_the_development_servers_page() {
    let mut plugin = shell::plugin(shell(true, false));
    assert!(loads(&mut plugin, DEV_SERVER));
}

#[test]
fn every_build_loads_the_built_in_page_and_refuses_any_other_address() {
    for development_build in [false, true] {
        let mut plugin = shell::plugin(shell(development_build, false));
        assert!(loads(&mut plugin, "tauri://localhost/index.html"));
        assert!(
            !loads(&mut plugin, "https://example.com/"),
            "the window leaves the app's page"
        );
    }
}

#[test]
fn the_page_is_marked_for_the_setting_before_it_draws() {
    for reduced in [false, true] {
        let plugin: TauriPlugin<MockRuntime> = shell::plugin(shell(true, reduced));
        assert_eq!(
            plugin.initialization_script().as_deref(),
            Some(transparency_script(reduced)),
            "the page's first mark with Reduce Transparency {}",
            if reduced { "on" } else { "off" }
        );
    }
}

#[test]
fn the_app_follows_the_setting_from_its_start() {
    let followed = Arc::new(Mutex::new(0));
    let count = Arc::clone(&followed);
    let shell = Shell {
        follow_transparency: Box::new(move |_| *count.lock().unwrap() += 1),
        ..shell(true, false)
    };
    let _app = mock_builder()
        .plugin(shell::plugin(shell))
        .build(mock_context(noop_assets()))
        .expect("the mock app doesn't build");
    assert_eq!(
        *followed.lock().unwrap(),
        1,
        "the app doesn't follow Reduce Transparency while it runs"
    );
}
