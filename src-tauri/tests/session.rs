//! Checks runs of the app without a window: a start, moves and resizes, then a quit. Each test keeps its data in a
//! temporary folder it creates, which stands for the app's data folder.

mod common;

use std::path::Path;

use common::{TempFolder, snapshot};
use e6_code::session::{
    DEV_IDENTIFIER, Screens, Session, WINDOW_FILE, data_folder, fresh_start_requested,
    run_identifier,
};
use e6_code::store::DATA_VERSION;
use e6_code::window_place::{Place, Rect, Size};

const MAIN: Rect = Rect {
    x: 0.0,
    y: 25.0,
    width: 1440.0,
    height: 875.0,
};

fn screens() -> Screens {
    Screens {
        main: MAIN,
        all: vec![MAIN],
        frame: Size {
            width: 0.0,
            height: 28.0,
        },
    }
}

fn place(x: f64, y: f64, width: f64, height: f64) -> Place {
    Place {
        x,
        y,
        width,
        height,
    }
}

/// The default size, 1280 × 800 since BD-002, centred on `MAIN` with its title bar: (1440 - 1280) / 2 = 80 across,
/// and 25 + (875 - 800 - 28) / 2 = 48.5 down.
fn centred_default() -> Place {
    place(80.0, 48.5, 1280.0, 800.0)
}

fn start(folder: &Path) -> Session {
    Session::start(folder, &screens(), false)
}

fn start_fresh(folder: &Path) -> Session {
    Session::start(folder, &screens(), true)
}

fn store(folder: &Path, json: &str) {
    std::fs::write(folder.join(WINDOW_FILE), json).unwrap();
}

#[test]
fn the_first_start_opens_at_the_default_place_and_the_quit_saves_it() {
    let temp = TempFolder::new("session");
    let folder = temp.path().join("not-created-yet");
    let mut session = start(&folder);
    assert_eq!(session.place(), centred_default());
    assert!(!folder.exists(), "the start wrote {}", folder.display());

    assert!(session.save().unwrap());
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join(WINDOW_FILE)).unwrap()).unwrap();
    assert_eq!(
        stored,
        serde_json::json!({
            "dataVersion": DATA_VERSION,
            "data": { "x": 80.0, "y": 48.5, "width": 1280.0, "height": 800.0 }
        })
    );
}

#[test]
fn the_window_opens_where_it_was_when_the_app_quit() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    let mut session = start(folder);
    session.window_changed(place(100.0, 200.0, 900.0, 500.0));
    session.window_changed(place(140.0, 60.0, 1000.0, 700.0));
    assert!(session.save().unwrap());

    assert_eq!(start(folder).place(), place(140.0, 60.0, 1000.0, 700.0));
}

#[test]
fn a_quit_with_nothing_changed_since_the_last_save_writes_nothing() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    let mut session = start(folder);
    session.window_changed(place(100.0, 200.0, 900.0, 500.0));
    assert!(session.save().unwrap());
    assert!(!session.save().unwrap(), "saved twice");

    let mut session = start(folder);
    assert!(
        !session.save().unwrap(),
        "saved after a start with no change"
    );
    session.window_changed(place(100.0, 200.0, 900.0, 500.0));
    assert!(!session.save().unwrap(), "saved the same place again");
}

#[test]
fn a_stored_place_on_no_screen_opens_centred_at_the_default_size() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    store(
        folder,
        &format!(
            r#"{{ "dataVersion": {DATA_VERSION}, "data": {{ "x": 5000, "y": 200, "width": 900, "height": 500 }} }}"#
        ),
    );
    assert_eq!(start(folder).place(), centred_default());
}

#[test]
fn a_stored_place_no_window_can_have_is_fitted_to_the_screen() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    store(
        folder,
        &format!(
            r#"{{ "dataVersion": {DATA_VERSION}, "data": {{ "x": 100, "y": -40, "width": 0, "height": 1e300 }} }}"#
        ),
    );
    assert_eq!(start(folder).place(), place(100.0, 25.0, 600.0, 847.0));
}

#[test]
fn unreadable_data_is_set_aside_and_later_starts_keep_the_copy() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    let first = format!(r#"{{ "dataVersion": {DATA_VERSION}, "data": {{ "x": "#).into_bytes();
    std::fs::write(folder.join(WINDOW_FILE), &first).unwrap();

    let mut session = start(folder);
    assert_eq!(session.place(), centred_default());
    let copy_1 = folder.join("set-aside").join("window-unreadable-1.json");
    assert_eq!(std::fs::read(&copy_1).unwrap(), first);
    session.window_changed(place(100.0, 200.0, 900.0, 500.0));
    assert!(session.save().unwrap());

    // A second start reads the new data and leaves the copy alone.
    let mut session = start(folder);
    assert_eq!(session.place(), place(100.0, 200.0, 900.0, 500.0));
    session.window_changed(place(110.0, 200.0, 900.0, 500.0));
    assert!(session.save().unwrap());
    assert_eq!(std::fs::read(&copy_1).unwrap(), first);

    // Unreadable data again: a new copy, and the first one is still there, unchanged.
    let second = b"\xff\xfe second".to_vec();
    std::fs::write(folder.join(WINDOW_FILE), &second).unwrap();
    assert_eq!(start(folder).place(), centred_default());
    let copy_2 = folder.join("set-aside").join("window-unreadable-2.json");
    assert_eq!(std::fs::read(&copy_2).unwrap(), second);
    assert_eq!(std::fs::read(&copy_1).unwrap(), first);
}

#[test]
fn newer_data_is_byte_for_byte_unchanged_after_a_resize_and_a_quit() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    store(
        folder,
        &format!(
            "{{\"dataVersion\":{},\"data\":{{\"x\":1,\"y\":2,\"width\":900,\"height\":700,\"tabs\":[]}}}}",
            DATA_VERSION + 1
        ),
    );
    let before = snapshot(folder);

    let mut session = start(folder);
    assert_eq!(session.place(), centred_default());
    session.window_changed(place(100.0, 200.0, 1000.0, 700.0));
    assert!(!session.save().unwrap());

    assert_eq!(snapshot(folder), before);
}

/// BD-003, criterion 11: the window's place stored before BD-003, under data version 1, is upgraded at the start. A
/// copy of the file is kept as it was, and the window opens where it was.
#[test]
fn a_place_stored_before_bd_003_is_upgraded_with_a_copy_and_the_window_opens_there() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    let bytes =
        r#"{ "dataVersion": 1, "data": { "x": 100, "y": 200, "width": 900, "height": 500 } }"#;
    store(folder, bytes);

    let mut session = start(folder);
    assert_eq!(session.place(), place(100.0, 200.0, 900.0, 500.0));
    let copy = folder.join("set-aside").join("window-version-1-1.json");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), bytes);
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join(WINDOW_FILE)).unwrap()).unwrap();
    assert_eq!(
        stored,
        serde_json::json!({
            "dataVersion": DATA_VERSION,
            "data": { "x": 100.0, "y": 200.0, "width": 900.0, "height": 500.0 }
        })
    );
    assert!(!session.save().unwrap(), "saved the upgraded place again");
    assert_eq!(start(folder).place(), place(100.0, 200.0, 900.0, 500.0));
}

#[test]
fn a_fresh_start_sets_the_stored_data_aside_and_opens_at_the_default_place() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    let mut session = start(folder);
    session.window_changed(place(100.0, 200.0, 900.0, 500.0));
    assert!(session.save().unwrap());
    let saved = std::fs::read(folder.join(WINDOW_FILE)).unwrap();

    let mut session = start_fresh(folder);
    assert_eq!(session.place(), centred_default());
    let copy_1 = folder.join("set-aside").join("window-fresh-start-1.json");
    assert_eq!(std::fs::read(&copy_1).unwrap(), saved);
    assert!(!folder.join(WINDOW_FILE).exists());
    session.window_changed(place(300.0, 100.0, 700.0, 450.0));
    assert!(session.save().unwrap());

    assert_eq!(start_fresh(folder).place(), centred_default());
    let copy_2 = folder.join("set-aside").join("window-fresh-start-2.json");
    assert!(copy_2.exists());
    assert_eq!(std::fs::read(&copy_1).unwrap(), saved);
}

#[test]
fn a_fresh_start_leaves_newer_data_alone() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    store(
        folder,
        &format!(r#"{{ "dataVersion": {}, "data": {{}} }}"#, DATA_VERSION + 1),
    );
    let before = snapshot(folder);

    let mut session = start_fresh(folder);
    assert_eq!(session.place(), centred_default());
    session.window_changed(place(100.0, 200.0, 1000.0, 700.0));
    assert!(!session.save().unwrap());

    assert_eq!(snapshot(folder), before);
}

#[test]
fn the_data_folder_is_named_after_the_identifier_in_application_support() {
    assert_eq!(
        data_folder(Path::new("/Users/someone"), DEV_IDENTIFIER),
        Path::new("/Users/someone/Library/Application Support/com.e6code.desktop.dev")
    );
}

#[test]
fn a_debug_build_always_runs_with_the_development_identifier_and_a_release_build_with_its_own() {
    assert_eq!(run_identifier("com.e6code.desktop", true), DEV_IDENTIFIER);
    assert_eq!(run_identifier(DEV_IDENTIFIER, true), DEV_IDENTIFIER);
    assert_eq!(
        run_identifier("com.e6code.desktop", false),
        "com.e6code.desktop"
    );
}

#[test]
fn only_a_development_run_can_ask_for_a_fresh_start() {
    assert_eq!(DEV_IDENTIFIER, "com.e6code.desktop.dev");
    assert!(fresh_start_requested(DEV_IDENTIFIER, Some("1".as_ref())));
    assert!(!fresh_start_requested(DEV_IDENTIFIER, None));
    assert!(!fresh_start_requested(DEV_IDENTIFIER, Some("0".as_ref())));
    assert!(!fresh_start_requested(
        "com.e6code.desktop",
        Some("1".as_ref())
    ));
}

/// BD-005: the window's place, stored by the first data version, survives the upgrade, and a copy of it is kept.
#[test]
fn a_place_stored_by_the_first_data_version_is_upgraded_and_kept() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    let older =
        r#"{ "dataVersion": 1, "data": { "x": 140, "y": 60, "width": 1000, "height": 700 } }"#;
    store(folder, older);

    let mut session = start(folder);
    assert_eq!(session.place(), place(140.0, 60.0, 1000.0, 700.0));
    let copy = folder.join("set-aside").join("window-version-1-1.json");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join(WINDOW_FILE)).unwrap()).unwrap();
    assert_eq!(stored["dataVersion"], DATA_VERSION);
    assert!(!session.save().unwrap(), "saved the upgraded place again");

    assert_eq!(start(folder).place(), place(140.0, 60.0, 1000.0, 700.0));
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);
}

/// BD-005, "Shared pieces": that slice took data version 3, after BD-003's 2. The window's place stored by version 2
/// is upgraded at the start, a copy is kept, and the window opens where it was.
#[test]
fn a_place_stored_by_data_version_2_is_upgraded_and_kept() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    let older =
        r#"{ "dataVersion": 2, "data": { "x": 120, "y": 80, "width": 960, "height": 640 } }"#;
    store(folder, older);

    let mut session = start(folder);
    assert_eq!(session.place(), place(120.0, 80.0, 960.0, 640.0));
    let copy = folder.join("set-aside").join("window-version-2-1.json");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join(WINDOW_FILE)).unwrap()).unwrap();
    assert_eq!(stored["dataVersion"], DATA_VERSION);
    assert!(!session.save().unwrap(), "saved the upgraded place again");
    assert_eq!(start(folder).place(), place(120.0, 80.0, 960.0, 640.0));
}

/// BD-012 criterion 25: this slice takes data version 4, after BD-005's 3. The window's place stored by version 3 is
/// upgraded at the start, a copy is kept, and the window opens where it was.
#[test]
fn a_place_stored_by_data_version_3_is_upgraded_and_kept() {
    let temp = TempFolder::new("session");
    let folder = temp.path();
    let older =
        r#"{ "dataVersion": 3, "data": { "x": 160, "y": 90, "width": 1100, "height": 720 } }"#;
    store(folder, older);

    let mut session = start(folder);
    assert_eq!(session.place(), place(160.0, 90.0, 1100.0, 720.0));
    let copy = folder.join("set-aside").join("window-version-3-1.json");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join(WINDOW_FILE)).unwrap()).unwrap();
    assert_eq!(stored["dataVersion"], DATA_VERSION);
    assert!(!session.save().unwrap(), "saved the upgraded place again");
    assert_eq!(start(folder).place(), place(160.0, 90.0, 1100.0, 720.0));
}
