//! The values the app gives the core's own plugin as it starts (BD-002, "A Mac app, not a web page" and "Reduce
//! Transparency"): only a development build loads the development server's page, the page starts marked as the Mac
//! reports Reduce Transparency, and the shell follows its changes with the Mac's follower. The app's start registers
//! the plugin with these values.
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

/// The shell follows Reduce Transparency with the follower it is made with: each change that follower reports reaches
/// the callback given to the shell's follower. The plugin's own callback, which marks the page, isn't checked here: the
/// mock app doesn't show what a page evaluated.
#[test]
fn the_shell_follows_changes_with_the_follower_it_is_made_with() {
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
        "the shell's follower doesn't pass on the changes of Reduce Transparency"
    );
}

/// Rust source without its comments and with each plain string emptied. Block comments nest, as they do in Rust. It
/// doesn't know char literals or raw strings: a quote in one throws it off, and the text after it counts as code.
fn code_only(source: &str) -> String {
    let mut code = String::new();
    let mut open_comments = 0;
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('/', Some('*')) => {
                chars.next();
                open_comments += 1;
            }
            ('*', Some('/')) if open_comments > 0 => {
                chars.next();
                open_comments -= 1;
            }
            _ if open_comments > 0 => {}
            ('/', Some('/')) => {
                chars.by_ref().find(|&c| c == '\n');
                code.push('\n');
            }
            ('"', _) => {
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => {
                            chars.next();
                        }
                        '"' => break,
                        _ => {}
                    }
                }
                code.push_str("\"\"");
            }
            _ => code.push(c),
        }
    }
    code
}

/// `run()`'s code without comments or string text, and with no spaces, so the way it is laid out doesn't matter.
fn run_code() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
    let code = code_only(&text);
    let (_, from_run) = code
        .split_once("pub fn run() {")
        .expect("the core has no run()");
    let (body, _) = from_run.split_once("\n}\n").expect("run() doesn't end");
    body.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replace(",)", ")")
}

/// The checks above call `Shell::of_this_build` themselves. The app's start must register the plugin it makes, with
/// the config's development server and the Mac's own reader and follower of Reduce Transparency.
#[test]
fn the_app_starts_with_the_core_plugin_of_this_build() {
    assert!(
        run_code().contains(
            "tauri::Builder::default()\
             .plugin(shell::plugin(Shell::of_this_build(\
             context.config().build.dev_url.clone(),\
             transparency::reduced_now,\
             transparency::follow_changes)))"
        ),
        "run() doesn't register the core's plugin with this build's values"
    );
}

/// BD-005: the app's start reads the stored theme choice and macOS's appearance before the window is made, registers
/// the theme plugin with them and with the Mac's follower of the appearance, keeps the choice for the run, and lets the
/// page choose a theme.
#[test]
fn the_app_starts_with_the_stored_theme_choice_and_follows_macos() {
    let code = run_code();
    for part in [
        "lettheme=Theme::start(folder.as_deref(),fresh,theme::macos_now());",
        ".plugin(theme::plugin(&theme,theme::follow_macos))",
        ".manage(Mutex::new(theme))",
        ".invoke_handler(commands())",
    ] {
        assert!(code.contains(part), "run() lacks {part}");
    }
    let lib = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs"))
        .expect("cannot read src/lib.rs");
    let lib = code_only(&lib);
    let (_, handlers) = lib
        .split_once("fn commands<")
        .expect("the core has no commands()");
    let (handlers, _) = handlers
        .split_once("\n}\n")
        .expect("commands() doesn't end");
    assert!(
        handlers.contains("theme::choose_theme,"),
        "commands() lacks theme::choose_theme"
    );
}
