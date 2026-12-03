//! Checks the app's identity and security settings in the Tauri configuration files.

use std::path::Path;

use serde_json::Value;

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

#[test]
fn the_development_policy_allows_only_the_local_dev_server() {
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
