//! BD-005, "Appearance" and "What the app guarantees": the theme choice, how it is kept between runs, and the theme
//! the window shows for it. Each test keeps its data in a temporary folder it creates, which stands for the app's data
//! folder.

mod common;

use std::path::Path;

use common::{TempFolder, snapshot};
use e6_code::appearance::Appearance;
use e6_code::store::DATA_VERSION;
use e6_code::theme::{Choice, SETTINGS_FILE, ThemeChoice};

fn start(folder: &Path) -> ThemeChoice {
    ThemeChoice::start(Some(folder), false)
}

#[test]
fn with_nothing_stored_system_is_chosen_and_nothing_is_written() {
    let temp = TempFolder::new("theme");
    let folder = temp.path().join("not-created-yet");
    assert_eq!(start(&folder).choice(), Choice::System);
    assert!(!folder.exists(), "the start wrote {}", folder.display());
}

#[test]
fn a_choice_survives_a_quit_and_a_new_start() {
    let temp = TempFolder::new("theme");
    let folder = temp.path();
    let mut theme = start(folder);
    theme.choose(Choice::Light);
    assert_eq!(theme.choice(), Choice::Light);
    assert_eq!(start(folder).choice(), Choice::Light);

    let mut theme = start(folder);
    theme.choose(Choice::Dark);
    assert_eq!(start(folder).choice(), Choice::Dark);
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join(SETTINGS_FILE)).unwrap()).unwrap();
    assert_eq!(
        stored,
        serde_json::json!({ "dataVersion": DATA_VERSION, "data": { "theme": "dark" } })
    );

    let mut theme = start(folder);
    theme.choose(Choice::System);
    assert_eq!(start(folder).choice(), Choice::System);
}

#[test]
fn an_unreadable_choice_starts_with_system_and_is_set_aside_unchanged() {
    let samples = [
        b"{ \"dataVersion\": ".to_vec(),
        format!(r#"{{ "dataVersion": {DATA_VERSION}, "data": {{ "theme": "sepia" }} }}"#)
            .into_bytes(),
        b"\xff\xfe".to_vec(),
    ];
    for sample in samples {
        let temp = TempFolder::new("theme");
        let folder = temp.path();
        std::fs::write(folder.join(SETTINGS_FILE), &sample).unwrap();

        assert_eq!(start(folder).choice(), Choice::System);
        let copy = folder.join("set-aside").join("settings-unreadable-1.json");
        assert_eq!(std::fs::read(&copy).unwrap(), sample);
    }
}

/// A choice that can't be saved applies for the run. The start reports nothing to the user: `choose` returns nothing.
#[test]
fn a_choice_that_cannot_be_saved_applies_for_this_run() {
    // Newer data: nothing is saved over it.
    let temp = TempFolder::new("theme");
    let folder = temp.path();
    let newer = format!(
        r#"{{ "dataVersion": {}, "data": {{ "theme": "dark" }} }}"#,
        DATA_VERSION + 1
    );
    std::fs::write(folder.join(SETTINGS_FILE), &newer).unwrap();
    let before = snapshot(folder);
    let mut theme = start(folder);
    assert_eq!(theme.choice(), Choice::System);
    theme.choose(Choice::Light);
    assert_eq!(theme.choice(), Choice::Light);
    assert_eq!(snapshot(folder), before);

    // A data folder that can't be made: its place is a file.
    let temp = TempFolder::new("theme");
    let blocked = temp.path().join("a-file");
    std::fs::write(&blocked, b"not a folder").unwrap();
    let mut theme = start(&blocked.join("data"));
    theme.choose(Choice::Dark);
    assert_eq!(theme.choice(), Choice::Dark);

    // No data folder at all.
    let mut theme = ThemeChoice::start(None, false);
    assert_eq!(theme.choice(), Choice::System);
    theme.choose(Choice::Light);
    assert_eq!(theme.choice(), Choice::Light);
}

#[test]
fn a_fresh_start_sets_the_choice_aside_and_starts_with_system() {
    let temp = TempFolder::new("theme");
    let folder = temp.path();
    start(folder).choose(Choice::Dark);
    let saved = std::fs::read(folder.join(SETTINGS_FILE)).unwrap();

    assert_eq!(
        ThemeChoice::start(Some(folder), true).choice(),
        Choice::System
    );
    let copy = folder.join("set-aside").join("settings-fresh-start-1.json");
    assert_eq!(std::fs::read(copy).unwrap(), saved);
}

#[test]
fn system_shows_macos_appearance_and_light_or_dark_shows_itself() {
    for macos in [Appearance::Light, Appearance::Dark] {
        assert_eq!(Choice::System.shown(macos), macos);
        assert_eq!(Choice::Light.shown(macos), Appearance::Light);
        assert_eq!(Choice::Dark.shown(macos), Appearance::Dark);
    }
}

/// What the app asks macOS to draw its own parts in (menus, alerts, the About window, the folder chooser): nothing of
/// its own for System, so they follow macOS, and the chosen theme otherwise.
#[test]
fn the_apps_own_macos_parts_follow_the_choice() {
    assert_eq!(Choice::System.app_theme(), None);
    assert_eq!(Choice::Light.app_theme(), Some(tauri::Theme::Light));
    assert_eq!(Choice::Dark.app_theme(), Some(tauri::Theme::Dark));
}
