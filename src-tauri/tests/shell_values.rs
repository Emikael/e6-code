//! The values the app gives the core's own plugin as it starts (BD-002, "A Mac app, not a web page" and "Reduce
//! Transparency"): only a development build loads the development server's page, the page starts marked as the Mac
//! reports Reduce Transparency, and each change the Mac reports reaches the page.
//!
//! A debug build is a development build and a release build isn't, so a debug run can't tell a release build's value
//! from a development build's. CI runs this file on a release build too.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use e6_code::shell::{self, Shell};
use e6_code::transparency::transparency_script;
use tauri::plugin::{Plugin, TauriPlugin};
use tauri::test::{MockRuntime, mock_app};
use tauri::{Url, WebviewUrl, WebviewWindowBuilder};

/// The development server's address, the config's `build.devUrl`.
fn dev_url() -> Url {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
    let config: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|err| panic!("{} isn't JSON: {err}", path.display()));
    let address = config["build"]["devUrl"]
        .as_str()
        .expect("the config has no build.devUrl");
    Url::parse(address).unwrap_or_else(|err| panic!("{address} isn't an address: {err}"))
}

/// Whether the plugin lets the app's window load the address.
fn loads(plugin: &mut TauriPlugin<MockRuntime>, address: &Url) -> bool {
    let app = mock_app();
    let window = WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("the mock window doesn't build");
    plugin.on_navigation(window.as_ref(), address)
}

#[test]
fn only_a_debug_build_loads_the_development_servers_page() {
    let mut plugin = shell::plugin(Shell::of_this_build(Some(dev_url()), || false, |_| {}));
    let debug = cfg!(debug_assertions);
    assert_eq!(
        loads(&mut plugin, &dev_url()),
        debug,
        "a {} build {} the development server's page",
        if debug { "debug" } else { "release" },
        if debug { "refuses" } else { "loads" },
    );
}

/// The value the Mac reports at start, whichever it is, is the page's first mark.
#[test]
fn the_page_starts_marked_as_the_mac_reports_reduce_transparency() {
    for reported in [false, true] {
        let plugin: TauriPlugin<MockRuntime> = shell::plugin(Shell::of_this_build(
            Some(dev_url()),
            move || reported,
            |_| {},
        ));
        assert_eq!(
            plugin.initialization_script().as_deref(),
            Some(transparency_script(reported)),
            "the page's first mark when the Mac reports Reduce Transparency {}",
            if reported { "on" } else { "off" }
        );
    }
}

/// Each change the Mac's follower reports reaches the callback the plugin gives it.
#[test]
fn each_change_the_macs_follower_reports_reaches_the_plugin() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let record = Arc::clone(&heard);
    let shell = Shell::of_this_build(
        Some(dev_url()),
        || false,
        |on_change| {
            on_change(true);
            on_change(false);
        },
    );
    (shell.follow_transparency)(Box::new(move |reduced| {
        record
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(reduced);
    }));
    assert_eq!(
        *heard.lock().unwrap(),
        [true, false],
        "the plugin doesn't hear the changes of Reduce Transparency"
    );
}
