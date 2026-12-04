//! BD-002, "Moving the window": a double-click on a drag strip does what macOS's setting for a double-click on a title
//! bar says. macOS keeps that setting in the global defaults as `AppleActionOnDoubleClick`; older systems kept only the
//! `AppleMiniaturizeOnDoubleClick` switch.

use std::path::Path;

use e6_code::title_bar::{DoubleClick, double_click_action};

#[test]
fn each_setting_gives_its_action() {
    assert_eq!(
        double_click_action(Some("Maximize"), false),
        DoubleClick::Zoom
    );
    assert_eq!(double_click_action(Some("Fill"), false), DoubleClick::Zoom);
    assert_eq!(
        double_click_action(Some("Minimize"), false),
        DoubleClick::Minimize
    );
    assert_eq!(
        double_click_action(Some("None"), false),
        DoubleClick::Nothing
    );
}

#[test]
fn with_no_setting_the_older_switch_decides() {
    assert_eq!(double_click_action(None, true), DoubleClick::Minimize);
    assert_eq!(double_click_action(None, false), DoubleClick::Zoom);
}

#[test]
fn the_setting_wins_over_the_older_switch() {
    assert_eq!(
        double_click_action(Some("Maximize"), true),
        DoubleClick::Zoom
    );
    assert_eq!(
        double_click_action(Some("None"), true),
        DoubleClick::Nothing
    );
}

#[test]
fn a_setting_the_core_does_not_know_zooms() {
    assert_eq!(double_click_action(Some("Tile"), false), DoubleClick::Zoom);
    assert_eq!(double_click_action(Some(""), true), DoubleClick::Zoom);
}

/// The page's drag strips send `title_bar_double_click` (src/App.tsx), and the core handles a command of that name.
#[test]
fn the_core_handles_the_command_the_page_sends() {
    let read = |file: &str| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        std::fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()))
    };
    assert!(read("../src/App.tsx").contains(r#"invoke("title_bar_double_click")"#));
    let lib = read("src/lib.rs");
    let handler = lib
        .split_once("generate_handler![")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(commands, _)| commands)
        .expect("the core registers no commands");
    assert!(
        handler
            .split(',')
            .any(|command| command.trim().rsplit("::").next() == Some("title_bar_double_click")),
        "the core doesn't register title_bar_double_click: {handler}"
    );
}
