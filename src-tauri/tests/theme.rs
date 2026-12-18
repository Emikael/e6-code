//! BD-005, "Appearance" and "What the app guarantees": the theme choice, how it is kept between runs, and the theme
//! the window shows for it. Each test keeps its data in a temporary folder it creates, which stands for the app's data
//! folder.

mod common;
#[path = "common/screen.rs"]
mod screen;

use std::path::Path;

use std::sync::{Arc, Mutex};

use common::{TempFolder, snapshot};
use e6_code::appearance::Appearance;
use e6_code::store::DATA_VERSION;
use e6_code::theme::{self, Choice, SETTINGS_FILE, Theme, ThemeChoice, page_script};
use screen::{Asked, Recorder};
use serde_json::json;
use tauri::Manager;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::plugin::{Plugin, TauriPlugin};
use tauri::test::MockRuntime;
use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};
use tauri::webview::InvokeRequest;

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
    assert_eq!(theme.shown(), Appearance::Light);
    assert_eq!(
        theme.macos(),
        Appearance::Light,
        "macOS's appearance is kept with Light chosen"
    );
    assert_eq!(
        theme.page_script(),
        page_script(Choice::Light, Appearance::Light)
    );
    theme.macos_changed(Appearance::Dark);
    assert_eq!(theme.shown(), Appearance::Light);
    assert_eq!(
        theme.macos(),
        Appearance::Dark,
        "macOS's appearance is kept with Light chosen"
    );
    assert_eq!(
        theme.page_script(),
        page_script(Choice::Light, Appearance::Dark)
    );
    theme.macos_changed(Appearance::Light);

    theme.choose(Choice::System);
    assert_eq!(theme.shown(), Appearance::Light);
    theme.macos_changed(Appearance::Dark);
    assert_eq!(theme.shown(), Appearance::Dark);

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

/// A mock app that keeps `theme` as the run's theme, as the app does.
fn app_with(theme: Theme) -> tauri::App<MockRuntime> {
    mock_builder()
        .manage(Mutex::new(theme))
        .build(mock_context(noop_assets()))
        .expect("the mock app builds")
}

/// BD-005 criteria 4 and 16: a choice applies at once to the app's own parts, the window's background and the page,
/// and is kept.
#[test]
fn choosing_a_theme_applies_it_to_the_apps_parts_the_window_and_the_page_and_keeps_it() {
    let temp = TempFolder::new("theme");
    let app = app_with(Theme::start(Some(temp.path()), false, Appearance::Dark));
    let screen = Recorder::default();
    theme::choose(app.handle(), &screen, Choice::Light);
    assert_eq!(
        screen.take(),
        [
            Asked::AppTheme(Some(tauri::Theme::Light)),
            Asked::Background(Appearance::Light),
            Asked::Page(page_script(Choice::Light, Appearance::Dark)),
        ]
    );
    theme::choose(app.handle(), &screen, Choice::System);
    assert_eq!(
        screen.take(),
        [
            Asked::AppTheme(None),
            Asked::Background(Appearance::Dark),
            Asked::Page(page_script(Choice::System, Appearance::Dark)),
        ]
    );
    assert_eq!(start(temp.path()).choice(), Choice::System);
}

/// BD-005 criterion 3: a change of macOS's appearance repaints the window and marks the page. It leaves how macOS
/// draws the app's own parts alone: that follows the choice, which didn't change.
#[test]
fn a_macos_change_repaints_the_window_and_marks_the_page() {
    let temp = TempFolder::new("theme");
    let app = app_with(Theme::start(Some(temp.path()), false, Appearance::Dark));
    let screen = Recorder::default();
    theme::macos_changed(app.handle(), &screen, Appearance::Light);
    assert_eq!(
        screen.take(),
        [
            Asked::Background(Appearance::Light),
            Asked::Page(page_script(Choice::System, Appearance::Light)),
        ]
    );

    theme::choose(app.handle(), &screen, Choice::Light);
    screen.take();
    theme::macos_changed(app.handle(), &screen, Appearance::Dark);
    assert_eq!(
        screen.take(),
        [
            Asked::Background(Appearance::Light),
            Asked::Page(page_script(Choice::Light, Appearance::Dark)),
        ],
        "with Light chosen, the window stays light"
    );
}

/// The plugin hands `follow_macos` a callback, and macOS's appearance given to it reaches the run's theme.
#[test]
fn the_plugin_follows_macos_with_the_callback_it_hands_on() {
    type Callback = Box<dyn Fn(Appearance) + Send>;
    let temp = TempFolder::new("theme");
    let theme = Theme::start(Some(temp.path()), false, Appearance::Dark);
    let handed: Arc<Mutex<Option<Callback>>> = Arc::default();
    let keep = Arc::clone(&handed);
    let plugin: TauriPlugin<MockRuntime> = theme::plugin(&theme, move |callback| {
        *keep.lock().unwrap() = Some(callback);
    });
    let app = mock_builder()
        .plugin(plugin)
        .manage(Mutex::new(theme))
        .build(mock_context(noop_assets()))
        .expect("the mock app builds");
    let callback = handed
        .lock()
        .unwrap()
        .take()
        .expect("the plugin hands on a callback when the app starts");
    callback(Appearance::Light);
    let state = app.state::<Mutex<Theme>>();
    let theme = state.lock().unwrap();
    assert_eq!(theme.macos(), Appearance::Light);
    assert_eq!(theme.shown(), Appearance::Light);
}

/// BD-005 criteria 15 and 16, core part: before the window first shows, the app's own parts are drawn in the stored
/// choice and the window's background is painted in the theme shown.
#[test]
fn the_window_shows_the_stored_theme_at_start() {
    let temp = TempFolder::new("theme");
    start(temp.path()).choose(Choice::Dark);
    let screen = Recorder::default();
    let app = app_with(Theme::start(Some(temp.path()), false, Appearance::Light));
    theme::show_at_start(app.handle(), &screen);
    assert_eq!(
        screen.take(),
        [
            Asked::AppTheme(Some(tauri::Theme::Dark)),
            Asked::Background(Appearance::Dark),
        ]
    );

    let other = TempFolder::new("theme");
    let app = app_with(Theme::start(Some(other.path()), false, Appearance::Light));
    theme::show_at_start(app.handle(), &screen);
    assert_eq!(
        screen.take(),
        [Asked::AppTheme(None), Asked::Background(Appearance::Light)]
    );
}

/// macOS's appearance is dark when the user's `AppleInterfaceStyle` setting says so, and light otherwise.
#[test]
fn macos_appearance_comes_from_the_interface_style_setting() {
    assert_eq!(theme::appearance_of_style(Some("Dark")), Appearance::Dark);
    assert_eq!(theme::appearance_of_style(Some("dark")), Appearance::Dark);
    assert_eq!(theme::appearance_of_style(Some("Light")), Appearance::Light);
    assert_eq!(theme::appearance_of_style(None), Appearance::Light);
}

/// The page saves a choice with the command `choose_theme` and its argument `choice` (`src/main.tsx`); the core takes
/// those names and nothing else.
#[test]
fn the_page_chooses_with_the_choose_theme_command_and_its_choice_argument() {
    let app = mock_builder()
        .invoke_handler(tauri::generate_handler![theme::choose_theme])
        .build(mock_context(noop_assets()))
        .expect("the mock app builds");
    let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .expect("the mock window builds");
    let ask = |command: &str, body: serde_json::Value| {
        get_ipc_response(
            &webview,
            InvokeRequest {
                cmd: command.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: "tauri://localhost".parse().unwrap(),
                body: InvokeBody::Json(body),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_owned(),
            },
        )
        .is_ok()
    };
    assert!(ask("choose_theme", json!({ "choice": "light" })));
    assert!(ask("choose_theme", json!({ "choice": "system" })));
    assert!(!ask("choose_theme", json!({ "theme": "light" })));
    assert!(!ask("choose_theme", json!({ "choice": "sepia" })));
    assert!(!ask("choose", json!({ "choice": "light" })));
}

/// BD-005 criterion 8: the command the page asks keeps the choice for the next run. Tauri's mock runtime doesn't
/// implement setting the app's theme, so the command's run stops there, after the choice is kept; the test looks only
/// at what was kept.
#[test]
fn the_choose_theme_command_keeps_the_choice() {
    let temp = TempFolder::new("theme");
    let app = app_with(Theme::start(Some(temp.path()), false, Appearance::Dark));
    let handle = app.handle().clone();
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        theme::choose_theme(handle, Choice::Dark);
    }));
    assert_eq!(start(temp.path()).choice(), Choice::Dark);
}

/// BD-005, "Shared pieces": a theme choice kept under data version 2, by a build of this slice before BD-003 took that
/// version, is upgraded to this data version at the start, with a copy kept.
#[test]
fn a_choice_stored_by_data_version_2_is_upgraded_and_kept() {
    let temp = TempFolder::new("theme");
    let folder = temp.path();
    let older = r#"{ "dataVersion": 2, "data": { "theme": "light" } }"#;
    std::fs::write(folder.join(SETTINGS_FILE), older).unwrap();

    assert_eq!(start(folder).choice(), Choice::Light);
    let copy = folder.join("set-aside").join("settings-version-2-1.json");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join(SETTINGS_FILE)).unwrap()).unwrap();
    assert_eq!(stored["dataVersion"], DATA_VERSION);
    assert_eq!(start(folder).choice(), Choice::Light);
}

/// BD-012 criterion 25: this slice takes data version 4. A theme choice stored by version 3 is upgraded at the start,
/// with a copy kept.
#[test]
fn a_choice_stored_by_data_version_3_is_upgraded_and_kept() {
    let temp = TempFolder::new("theme");
    let folder = temp.path();
    let older = r#"{ "dataVersion": 3, "data": { "theme": "dark" } }"#;
    std::fs::write(folder.join(SETTINGS_FILE), older).unwrap();

    assert_eq!(start(folder).choice(), Choice::Dark);
    let copy = folder.join("set-aside").join("settings-version-3-1.json");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join(SETTINGS_FILE)).unwrap()).unwrap();
    assert_eq!(stored["dataVersion"], DATA_VERSION);
    assert_eq!(start(folder).choice(), Choice::Dark);
}
