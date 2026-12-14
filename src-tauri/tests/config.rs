//! Checks the app's identity and security settings in the Tauri configuration files.

use std::path::Path;

use e6_code::menu::{DOCK_REMOVE, DOCK_SHOW_IN_FINDER, Item, MENUS};
use e6_code::session::FRESH_START_VAR;
use e6_code::window_place::{DEFAULT_SIZE, MIN_SIZE};
use serde_json::Value;
use tauri::utils::acl::capability::Capability;

const RELEASE_CONFIG: &str = "tauri.conf.json";
const DEV_CONFIG: &str = "tauri.dev.conf.json";

fn read_config(file_name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file_name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|err| panic!("{} is not valid JSON: {err}", path.display()))
}

/// Splits a content security policy into its directives and their sources.
fn csp_directives(policy: &str) -> Vec<(String, Vec<String>)> {
    policy
        .split(';')
        .map(str::trim)
        .filter(|directive| !directive.is_empty())
        .map(|directive| {
            let mut parts = directive.split_whitespace().map(str::to_owned);
            let name = parts.next().unwrap_or_default();
            (name, parts.collect())
        })
        .collect()
}

fn policy_at<'a>(config: &'a Value, key: &str) -> &'a str {
    config["app"]["security"][key]
        .as_str()
        .unwrap_or_else(|| panic!("app.security.{key} must be a policy string"))
}

#[test]
fn release_builds_use_the_release_identifier() {
    assert_eq!(
        read_config(RELEASE_CONFIG)["identifier"],
        "com.e6code.desktop"
    );
}

#[test]
fn development_builds_use_their_own_identifier() {
    let release = read_config(RELEASE_CONFIG);
    let dev = read_config(DEV_CONFIG);
    assert_eq!(dev["identifier"], "com.e6code.desktop.dev");
    assert_ne!(dev["identifier"], release["identifier"]);
}

/// `tauri dev` runs the bare executable, outside an app bundle, and macOS names an app's data folders after the
/// identifier of the bundle it runs from. So the development config has cargo start the executable through a script
/// that runs it from a bundle with the development identifier. Cargo runs in this folder and resolves the script's
/// path from here. The app's own data folder doesn't rest on the bundle: every debug build names it with the
/// development identifier, wherever its program runs from (`session::run_identifier`).
#[test]
fn development_runs_start_from_a_development_bundle() {
    const SCRIPT: &str = "../scripts/run-in-dev-bundle.sh";
    let runner = &read_config(DEV_CONFIG)["build"]["runner"];
    assert_eq!(runner["cmd"], "cargo");
    assert_eq!(
        runner["args"],
        serde_json::json!([
            "--config",
            format!("target.'cfg(target_os = \"macos\")'.runner = '{SCRIPT}'")
        ])
    );
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join(SCRIPT);
    assert!(script.is_file(), "{} is missing", script.display());
}

#[test]
fn release_builds_set_no_runner() {
    assert!(read_config(RELEASE_CONFIG)["build"]["runner"].is_null());
}

#[test]
fn the_app_has_one_window_titled_e6_code() {
    let config = read_config(RELEASE_CONFIG);
    assert_eq!(config["productName"], "E6 Code");
    let windows = config["app"]["windows"]
        .as_array()
        .expect("app.windows must be a list");
    assert_eq!(windows.len(), 1, "expected exactly one window");
    assert_eq!(windows[0]["title"], "E6 Code");
}

#[test]
fn the_window_opens_at_the_default_size_and_cannot_be_made_smaller_than_the_minimum() {
    let config = read_config(RELEASE_CONFIG);
    let window = &config["app"]["windows"][0];
    let size = |key: &str| {
        window[key]
            .as_f64()
            .unwrap_or_else(|| panic!("the window's {key} must be a number"))
    };
    assert_eq!(size("width"), DEFAULT_SIZE.width);
    assert_eq!(size("height"), DEFAULT_SIZE.height);
    assert_eq!(size("minWidth"), MIN_SIZE.width);
    assert_eq!(size("minHeight"), MIN_SIZE.height);
}

/// BD-002, the frame: no visible title bar, the content runs to the top edge, and the macOS window controls sit 20 px
/// from the left and top edges. The title isn't drawn, but the window keeps it for the Window menu, Mission Control and
/// VoiceOver. An overlay title bar keeps the frame's decorations, which the controls' position needs.
///
/// The position's x is the controls' left edge, but its y isn't their top edge: on the Mac the top edge sits 9 px above
/// y. Measured on the running app: y 20 puts it 11 px from the window's top, y 30 at 21 px and y 29 at 20 px.
#[test]
fn the_window_has_no_visible_title_bar_and_its_controls_sit_20_px_in() {
    let config = read_config(RELEASE_CONFIG);
    let window = &config["app"]["windows"][0];
    assert_eq!(window["titleBarStyle"], "Overlay");
    assert_eq!(window["hiddenTitle"], true);
    assert_eq!(
        window["trafficLightPosition"],
        serde_json::json!({ "x": 20, "y": 29 })
    );
    assert!(
        window.get("decorations").is_none() || window["decorations"] == true,
        "the window must keep its decorations"
    );
    assert_eq!(window["title"], "E6 Code");
}

/// The app shows the window once it has moved it to its saved place, so it never shows at the default place first.
#[test]
fn the_window_starts_hidden() {
    let config = read_config(RELEASE_CONFIG);
    assert_eq!(config["app"]["windows"][0]["visible"], false);
}

/// `pnpm dev:fresh` is `pnpm dev` with the variable that asks for a fresh start.
#[test]
fn dev_fresh_is_a_development_run_that_starts_with_no_stored_data() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../package.json");
    let package: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let scripts = &package["scripts"];
    let dev = scripts["dev"]
        .as_str()
        .expect("package.json has no dev script");
    assert_eq!(scripts["dev:fresh"], format!("{FRESH_START_VAR}=1 {dev}"));
}

#[test]
fn the_app_version_setting_matches_the_crate_version() {
    assert_eq!(
        read_config(RELEASE_CONFIG)["version"],
        env!("CARGO_PKG_VERSION")
    );
}

#[test]
fn the_release_policy_allows_no_remote_origins() {
    let config = read_config(RELEASE_CONFIG);
    let allowed = ["'self'", "'none'", "ipc:", "http://ipc.localhost"];
    let directives = csp_directives(policy_at(&config, "csp"));
    assert!(
        directives
            .iter()
            .any(|(name, sources)| name == "default-src" && sources == &["'self'"]),
        "default-src must be 'self' only"
    );
    for (name, sources) in &directives {
        for source in sources {
            assert!(
                allowed.contains(&source.as_str()),
                "{name} allows {source}, which is not a local source"
            );
        }
    }
}

/// `pnpm dev` merges the development config over the release config, so a policy or capability list set there, or a
/// null that removes `app` or `app.security`, would replace the one checked here.
#[test]
fn the_development_policy_allows_only_the_local_dev_server() {
    let dev = read_config(DEV_CONFIG);
    for pointer in ["/app", "/app/security"] {
        if let Some(value) = dev.pointer(pointer) {
            assert!(
                value.is_object(),
                "{DEV_CONFIG} sets {pointer} to {value}, which replaces the release policies"
            );
        }
    }
    for pointer in [
        "/app/security/csp",
        "/app/security/devCsp",
        "/app/security/capabilities",
    ] {
        assert!(
            dev.pointer(pointer).is_none(),
            "{DEV_CONFIG} sets {pointer}, which replaces the release policy"
        );
    }

    let config = read_config(RELEASE_CONFIG);
    let allowed = [
        "'self'",
        "'none'",
        "'unsafe-inline'",
        "ipc:",
        "http://ipc.localhost",
        "ws://localhost:1420",
    ];
    for (name, sources) in csp_directives(policy_at(&config, "devCsp")) {
        for source in &sources {
            assert!(
                allowed.contains(&source.as_str()),
                "{name} allows {source}, which is not a local source"
            );
        }
    }
    assert_eq!(config["build"]["devUrl"], "http://localhost:1420");
}

#[test]
fn the_policy_parser_reads_directives_and_sources() {
    assert_eq!(
        csp_directives("default-src 'self'; connect-src ipc: http://ipc.localhost;"),
        vec![
            ("default-src".to_owned(), vec!["'self'".to_owned()]),
            (
                "connect-src".to_owned(),
                vec!["ipc:".to_owned(), "http://ipc.localhost".to_owned()]
            ),
        ]
    );
}

/// BD-002, "A Mac app, not a web page": the web inspector doesn't open in a release build. Tauri allows the inspector
/// only in development builds unless its `devtools` feature is on. The check reads this package's manifest, which
/// doesn't name that feature, and the release config, whose windows don't ask for the inspector. It doesn't read
/// other packages' manifests.
#[test]
fn release_builds_have_no_web_inspector() {
    let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", manifest_path.display()));
    assert!(
        !manifest.contains("devtools"),
        "Cargo.toml turns on the web inspector"
    );
    let config = read_config(RELEASE_CONFIG);
    for window in config["app"]["windows"].as_array().unwrap() {
        assert_ne!(
            window["devtools"], true,
            "the window asks for the web inspector"
        );
    }
}

/// Tauri turns on every file in `capabilities/` unless the config names the ones it wants, so the config names the main
/// window's alone.
#[test]
fn the_config_turns_on_only_the_main_window_capability() {
    assert_eq!(
        read_config(RELEASE_CONFIG)["app"]["security"]["capabilities"],
        serde_json::json!(["main-window"])
    );
}

/// A capability file added beside `main-window.json`, for every window and with every command, is left off: the app
/// keeps only the capabilities its config names.
#[test]
fn an_extra_capability_file_grants_nothing() {
    let config: tauri::utils::config::Config = serde_json::from_value(read_config(RELEASE_CONFIG))
        .expect("tauri.conf.json is not a Tauri config");
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("capabilities");
    let mut files = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(&folder).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let capability: Capability = serde_json::from_str(&text).unwrap();
        files.insert(capability.identifier.clone(), capability);
    }
    let extra: Capability = serde_json::from_value(serde_json::json!({
        "identifier": "extra",
        "windows": ["*"],
        "permissions": ["core:default", "allow-shortcuts", "allow-choose-theme"]
    }))
    .unwrap();
    files.insert(extra.identifier.clone(), extra);

    let turned_on = tauri::utils::acl::get_capabilities(&config, files, None).unwrap();
    assert_eq!(turned_on.keys().collect::<Vec<_>>(), ["main-window"]);
}

/// Reads a file of the crate as text.
fn read_text(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()))
}

/// The text between `start` and the first `end` after it.
fn between<'a>(text: &'a str, start: &str, end: &str, file: &str) -> &'a str {
    text.split_once(start)
        .and_then(|(_, rest)| rest.split_once(end))
        .map(|(inside, _)| inside)
        .unwrap_or_else(|| panic!("{file} has no `{start}` ... `{end}`"))
}

/// The command names are kept by hand in three places: the handler in `lib.rs`, the app manifest in `build.rs` and the
/// main window's capability. A command registered in the handler alone builds, and the app refuses it at run time, so
/// the three lists must name the same commands.
#[test]
fn the_registered_commands_are_listed_in_the_build_and_allowed_in_the_capability() {
    let lib = read_text("src/lib.rs");
    let mut registered: Vec<String> = between(&lib, "generate_handler![", "]", "src/lib.rs")
        .split(',')
        .map(|path| {
            path.trim()
                .rsplit("::")
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .filter(|name| !name.is_empty())
        .collect();
    registered.sort();

    let build = read_text("build.rs");
    let mut built: Vec<String> = between(&build, "const COMMANDS: &[&str] = &[", "];", "build.rs")
        .split(',')
        .map(|name| name.trim().trim_matches('"').to_owned())
        .filter(|name| !name.is_empty())
        .collect();
    built.sort();

    let capability = read_config("capabilities/main-window.json");
    let mut allowed: Vec<String> = capability["permissions"]
        .as_array()
        .expect("main-window.json lists no permissions")
        .iter()
        .filter_map(Value::as_str)
        .filter_map(|permission| permission.strip_prefix("allow-"))
        .map(|command| command.replace('-', "_"))
        .collect();
    allowed.sort();

    assert!(!registered.is_empty(), "lib.rs registers no commands");
    assert_eq!(
        registered, built,
        "the commands lib.rs registers differ from the ones build.rs lists"
    );
    assert_eq!(
        registered, allowed,
        "the commands lib.rs registers differ from the ones main-window.json allows"
    );
}

/// BD-012 criterion 23: in the first worktree pull request, nothing that the window sends records a yes for a filter.
/// The page can send these commands and choose these menu items, and no others. A slice that adds one, as the one with
/// the filter dialog will (ENG-444), changes this list on purpose.
#[test]
fn the_window_can_send_only_these_commands_and_menu_choices() {
    let build = read_text("build.rs");
    let mut built: Vec<String> = between(&build, "const COMMANDS: &[&str] = &[", "];", "build.rs")
        .split(',')
        .map(|name| name.trim().trim_matches('"').to_owned())
        .filter(|name| !name.is_empty())
        .collect();
    built.sort();
    let mut commands = [
        "accept_offer",
        "add_dropped",
        "add_repository",
        "choose_another_folder",
        "choose_theme",
        "leave_offer",
        "open_added",
        "open_repository",
        "repositories",
        "repository_menu",
        "shortcuts",
        "title_bar_double_click",
    ];
    commands.sort_unstable();
    assert_eq!(built, commands, "the page's commands changed");

    let mut chosen: Vec<&str> = MENUS
        .iter()
        .flat_map(|menu| menu.items)
        .filter_map(|item| match item {
            Item::Own(command) => Some(command.id),
            Item::Action(action) => Some(action.id),
            _ => None,
        })
        .chain([DOCK_SHOW_IN_FINDER.id, DOCK_REMOVE.id])
        .collect();
    chosen.sort_unstable();
    let mut choices = [
        "add-repository",
        "dock-remove-repository",
        "dock-show-in-finder",
        "go-to-agents-at-work",
        "go-to-branches",
        "go-to-code",
        "go-to-overview",
        "go-to-pull-requests",
        "next-repository",
        "previous-repository",
        "remove-repository",
        "settings",
        "show-in-finder",
    ];
    choices.sort_unstable();
    assert_eq!(chosen, choices, "the menu's items changed");
}
