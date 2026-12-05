//! BD-005, "Appearance" and "What the app guarantees": the theme choice, how it is kept between runs, and the theme
//! the window shows for it. Each test keeps its data in a temporary folder it creates, which stands for the app's data
//! folder.

mod common;

use std::path::Path;

use common::{TempFolder, snapshot};
use e6_code::appearance::Appearance;
use e6_code::store::DATA_VERSION;
use e6_code::theme::{self, Choice, SETTINGS_FILE, Theme, ThemeChoice, page_script};
use tauri::plugin::{Plugin, TauriPlugin};
use tauri::test::MockRuntime;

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

const CHOICES: [Choice; 3] = [Choice::System, Choice::Light, Choice::Dark];
const APPEARANCES: [Appearance; 2] = [Appearance::Light, Appearance::Dark];

/// The core marks the page with the choice and macOS's own appearance, which the page can't read itself while the app
/// draws in a chosen theme, then tells the page the marks changed.
#[test]
fn the_page_is_marked_with_the_choice_and_macos_appearance() {
    assert_eq!(
        page_script(Choice::Light, Appearance::Dark),
        "(() => { const root = document.documentElement; root.dataset.themeChoice = \"light\"; \
         root.dataset.macosAppearance = \"dark\"; window.dispatchEvent(new Event(\"e6-theme\")); })();"
    );
    for choice in CHOICES {
        for macos in APPEARANCES {
            let script = page_script(choice, macos);
            let choice_name = serde_json::to_string(&choice).unwrap();
            let macos_name = if macos == Appearance::Dark {
                "dark"
            } else {
                "light"
            };
            assert!(script.contains(&format!("root.dataset.themeChoice = {choice_name};")));
            assert!(script.contains(&format!("root.dataset.macosAppearance = \"{macos_name}\";")));
        }
    }
}

/// BD-005 criterion 4, core part: with Light chosen while macOS is dark, the theme shown is light, and a later change in
/// macOS leaves it; System follows macOS again.
#[test]
fn a_chosen_theme_stays_while_macos_changes_and_system_follows_it() {
    let temp = TempFolder::new("theme");
    let mut theme = Theme::start(Some(temp.path()), false, Appearance::Dark);
    assert_eq!(theme.choice(), Choice::System);
    assert_eq!(theme.shown(), Appearance::Dark);

    theme.choose(Choice::Light);
    assert_eq!(theme.shown(), Appearance::Light);
    theme.macos_changed(Appearance::Light);
    theme.macos_changed(Appearance::Dark);
    assert_eq!(theme.shown(), Appearance::Light);
    assert_eq!(theme.macos(), Appearance::Dark);
    assert_eq!(
        theme.page_script(),
        page_script(Choice::Light, Appearance::Dark)
    );

    theme.choose(Choice::System);
    assert_eq!(theme.shown(), Appearance::Dark);
    theme.macos_changed(Appearance::Light);
    assert_eq!(theme.shown(), Appearance::Light);

    assert_eq!(start(temp.path()).choice(), Choice::System);
}

/// The page's first marks are the stored choice and macOS's appearance at start, so the first frame shows the chosen
/// theme.
#[test]
fn the_page_starts_marked_with_the_stored_choice() {
    let temp = TempFolder::new("theme");
    start(temp.path()).choose(Choice::Dark);
    for macos in APPEARANCES {
        let theme = Theme::start(Some(temp.path()), false, macos);
        let plugin: TauriPlugin<MockRuntime> = theme::plugin(&theme, |_| {});
        assert_eq!(
            plugin.initialization_script(),
            Some(page_script(Choice::Dark, macos)),
            "the page's first marks with Dark stored and macOS {macos:?}"
        );
    }
}

/// Review M1: macOS holds back its distributed notifications while the app isn't active, but the window's own theme
/// changes at once. With System chosen, the window draws in macOS's appearance, so its theme change is macOS's change.
/// With Light or Dark chosen, the window draws in the choice, and its theme says nothing about macOS.
#[test]
fn with_system_chosen_the_windows_theme_change_is_macos_change() {
    let temp = TempFolder::new("theme");
    let mut theme = Theme::start(Some(temp.path()), false, Appearance::Dark);
    assert!(theme.window_theme_changed(Appearance::Light));
    assert_eq!(theme.macos(), Appearance::Light);
    assert_eq!(theme.shown(), Appearance::Light);
    assert!(
        !theme.window_theme_changed(Appearance::Light),
        "the same appearance again is no change"
    );

    theme.choose(Choice::Dark);
    assert!(!theme.window_theme_changed(Appearance::Dark));
    assert_eq!(
        theme.macos(),
        Appearance::Light,
        "a chosen theme's window says nothing about macOS"
    );
}

/// Review M1, the app's part: a change of the window's theme reaches the run's theme, which the page is marked with.
#[test]
fn the_apps_theme_follows_the_windows_theme_change_while_system_is_chosen() {
    use std::sync::Mutex;
    use tauri::Manager;

    let temp = TempFolder::new("theme");
    let app = tauri::test::mock_app();
    app.manage(Mutex::new(Theme::start(
        Some(temp.path()),
        false,
        Appearance::Dark,
    )));
    theme::window_theme_changed(app.handle(), Appearance::Light);
    let state = app.state::<Mutex<Theme>>();
    let theme = state.lock().unwrap();
    assert_eq!(theme.macos(), Appearance::Light);
    assert_eq!(
        theme.page_script(),
        page_script(Choice::System, Appearance::Light)
    );
}
