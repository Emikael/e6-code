//! Checks how stored data is read and saved, in temporary folders the tests create.

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use common::{TempFolder, snapshot};
use e6_code::store::{DATA_VERSION, Found, Store};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Note {
    text: String,
}

const NAME: &str = "note.json";

/// The data version this build writes.
const V: u64 = DATA_VERSION;
/// A data version newer than this build's.
const NEWER: u64 = DATA_VERSION + 1;

fn note(text: &str) -> Note {
    Note {
        text: text.to_owned(),
    }
}

fn open(folder: &Path) -> (Store, Found<Note>) {
    Store::open(folder, NAME)
}

#[test]
fn reading_with_nothing_stored_finds_nothing_and_writes_nothing() {
    let temp = TempFolder::new("store");
    let folder = temp.path().join("not-created-yet");
    let (store, found) = open(&folder);
    assert_eq!(found, Found::Nothing);
    assert!(store.can_save());
    assert!(!folder.exists(), "reading created {}", folder.display());
}

#[test]
fn saved_data_reads_back_and_records_its_data_version() {
    let temp = TempFolder::new("store");
    let folder = temp.path().join("data");
    let (store, _) = open(&folder);
    assert!(store.save(&note("first")).unwrap());
    assert!(store.save(&note("second")).unwrap());

    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join(NAME)).unwrap()).unwrap();
    assert_eq!(
        stored,
        serde_json::json!({ "dataVersion": V, "data": { "text": "second" } })
    );
    assert_eq!(open(&folder).1, Found::Data(note("second")));
}

#[test]
fn unreadable_data_is_set_aside_with_its_bytes_unchanged() {
    let temp = TempFolder::new("store");
    let folder = temp.path();
    let bytes = b"\x00\xffnot { json".to_vec();
    std::fs::write(folder.join(NAME), &bytes).unwrap();

    let (store, found) = open(folder);
    let copy = folder.join("set-aside").join("note-unreadable-1.json");
    assert_eq!(found, Found::SetAside { copy: copy.clone() });
    assert_eq!(std::fs::read(&copy).unwrap(), bytes);
    assert!(!folder.join(NAME).exists());

    assert!(store.can_save());
    assert!(store.save(&note("after")).unwrap());
    assert_eq!(open(folder).1, Found::Data(note("after")));
    assert_eq!(std::fs::read(&copy).unwrap(), bytes);
}

#[test]
fn a_set_aside_copy_is_never_overwritten() {
    let temp = TempFolder::new("store");
    let folder = temp.path();
    let set_aside = folder.join("set-aside");
    std::fs::create_dir(&set_aside).unwrap();
    std::fs::write(set_aside.join("note-unreadable-1.json"), b"earlier copy").unwrap();

    std::fs::write(folder.join(NAME), b"first unreadable").unwrap();
    assert_eq!(
        open(folder).1,
        Found::SetAside {
            copy: set_aside.join("note-unreadable-2.json")
        }
    );
    std::fs::write(folder.join(NAME), b"second unreadable").unwrap();
    assert_eq!(
        open(folder).1,
        Found::SetAside {
            copy: set_aside.join("note-unreadable-3.json")
        }
    );

    let copies = snapshot(&set_aside);
    let bytes: Vec<&[u8]> = copies.values().flatten().map(Vec::as_slice).collect();
    assert_eq!(
        bytes,
        [
            &b"earlier copy"[..],
            &b"first unreadable"[..],
            &b"second unreadable"[..]
        ]
    );
}

#[test]
fn json_that_is_not_data_of_this_version_is_set_aside() {
    let samples = [
        "[]".to_owned(),
        "{}".to_owned(),
        r#"{ "data": { "text": "no version" } }"#.to_owned(),
        format!(r#"{{ "dataVersion": "{V}", "data": {{ "text": "version as text" }} }}"#),
        r#"{ "dataVersion": 0, "data": { "text": "version 0" } }"#.to_owned(),
        r#"{ "dataVersion": 1.5, "data": { "text": "version 1.5" } }"#.to_owned(),
        r#"{ "dataVersion": -2, "data": { "text": "negative version" } }"#.to_owned(),
        format!(r#"{{ "dataVersion": {V} }}"#),
        format!(r#"{{ "dataVersion": {V}, "data": "not a note" }}"#),
        format!(r#"{{ "dataVersion": {V}, "data": {{ "text": 7 }} }}"#),
    ];
    for sample in samples {
        let temp = TempFolder::new("store");
        let folder = temp.path();
        std::fs::write(folder.join(NAME), &sample).unwrap();
        let (store, found) = open(folder);
        assert!(
            matches!(found, Found::SetAside { .. }),
            "{sample} gave {found:?}"
        );
        assert!(store.can_save(), "{sample}");
        let copy = folder.join("set-aside").join("note-unreadable-1.json");
        assert_eq!(std::fs::read_to_string(copy).unwrap(), sample);
    }
}

#[test]
fn newer_data_is_left_byte_for_byte_and_nothing_is_saved_over_it() {
    let samples = [
        (
            NEWER,
            format!("{{\"dataVersion\":{NEWER},\"data\":{{\"text\":\"newer\"}}}}"),
        ),
        (
            NEWER,
            format!(
                "{{\n  \"data\": [1, 2, 3],\n  \"dataVersion\": {NEWER},\n  \"more\": true\n}}\n"
            ),
        ),
        (99, r#"{ "dataVersion": 99 }"#.to_owned()),
    ];
    for (version, sample) in samples {
        let temp = TempFolder::new("store");
        let folder = temp.path();
        std::fs::write(folder.join(NAME), &sample).unwrap();
        let before = snapshot(folder);

        let (store, found) = open(folder);
        assert_eq!(found, Found::Newer { version }, "{sample}");
        assert!(!store.can_save());
        assert!(!store.save(&note("over newer data")).unwrap());

        assert_eq!(snapshot(folder), before, "{sample}");
    }
}

/// Stores `sample`, then checks that it reads as data of `version`, that nothing can be saved over it, and that the
/// folder is byte for byte unchanged.
fn assert_left_alone_as_newer(sample: &str, version: u64) {
    let temp = TempFolder::new("store");
    let folder = temp.path();
    std::fs::write(folder.join(NAME), sample).unwrap();
    let before = snapshot(folder);

    let (store, found) = open(folder);
    let start: String = sample.chars().take(80).collect();
    assert_eq!(found, Found::Newer { version }, "{start}");
    assert!(!store.can_save(), "{start}");
    assert!(!store.save(&note("over newer data")).unwrap(), "{start}");
    assert_eq!(snapshot(folder), before, "{start}");
}

/// The version is read on its own: the rest of a newer file must be JSON, but what its data holds doesn't matter, even
/// a number too large for any number type or nesting deeper than a full read allows.
#[test]
fn newer_data_is_left_alone_whatever_its_data_holds() {
    let nested = |depth: usize| {
        format!(
            "{{\"data\":{}0{},\"dataVersion\":{NEWER}}}",
            "{\"a\":".repeat(depth),
            "}".repeat(depth)
        )
    };
    let samples = [
        format!(r#"{{"dataVersion":{NEWER},"data":1e400}}"#),
        format!(r#"{{"data":[-1e400,{{"x":1e999}}],"dataVersion":{NEWER}}}"#),
        format!(
            "{{\"dataVersion\":{NEWER},\"data\":{}{}}}",
            "[".repeat(200),
            "]".repeat(200)
        ),
        nested(200),
        nested(100_000),
    ];
    for sample in samples {
        assert_left_alone_as_newer(&sample, NEWER);
    }
}

/// When `dataVersion` is given twice, each value a version, the larger one counts, and a whole number too large for a
/// `u64` that a float can hold counts as the largest version: the file is left alone.
#[test]
fn a_version_given_twice_or_too_large_to_hold_is_left_alone() {
    assert_left_alone_as_newer(
        &format!(r#"{{"dataVersion":{NEWER},"dataVersion":{V},"data":{{}}}}"#),
        NEWER,
    );
    assert_left_alone_as_newer(
        &format!(
            r#"{{"dataVersion":{V},"data":{{}},"dataVersion":{}}}"#,
            NEWER + 1
        ),
        NEWER + 1,
    );
    assert_left_alone_as_newer(
        r#"{"dataVersion":18446744073709551616,"data":{}}"#,
        u64::MAX,
    );
}

/// What each `dataVersion` value gives, at the edges. A value that isn't a number, or a number beyond a float's
/// range, makes the whole file unreadable, even beside a version. A number written with a fraction or an exponent
/// gives no version, unless it is a whole number of 2^64 or more, which counts as the largest version, as a plain
/// whole number of 2^64 or more does. A value that gives no version is passed over beside one that does; with no
/// version at all, the file is unreadable.
#[test]
fn version_numbers_at_the_edges_set_the_file_aside_or_leave_it_alone() {
    let digits = |count: usize| format!("1{}", "0".repeat(count - 1));
    let set_aside = [
        r#"{"dataVersion":1e400,"data":{}}"#.to_owned(),
        format!(r#"{{"dataVersion":{},"data":{{}}}}"#, digits(400)),
        r#"{"dataVersion":2.0,"data":{}}"#.to_owned(),
        r#"{"dataVersion":2e0,"data":{}}"#.to_owned(),
        format!(r#"{{"dataVersion":{NEWER},"dataVersion":null,"data":{{}}}}"#),
    ];
    for sample in set_aside {
        let temp = TempFolder::new("store");
        let folder = temp.path();
        std::fs::write(folder.join(NAME), &sample).unwrap();
        let (store, found) = open(folder);
        let start: String = sample.chars().take(80).collect();
        let copy = folder.join("set-aside").join("note-unreadable-1.json");
        assert_eq!(found, Found::SetAside { copy: copy.clone() }, "{start}");
        assert!(store.can_save(), "{start}");
        assert_eq!(std::fs::read_to_string(copy).unwrap(), sample, "{start}");
    }

    assert_left_alone_as_newer(
        r#"{"dataVersion":18446744073709551616,"data":{}}"#,
        u64::MAX,
    );
    assert_left_alone_as_newer(
        &format!(r#"{{"dataVersion":{},"data":{{}}}}"#, digits(300)),
        u64::MAX,
    );
    assert_left_alone_as_newer(r#"{"dataVersion":1e20,"data":{}}"#, u64::MAX);
    assert_left_alone_as_newer(
        &format!(r#"{{"dataVersion":{NEWER},"dataVersion":2.0,"data":{{}}}}"#),
        NEWER,
    );
}

#[test]
fn a_file_that_cannot_be_read_is_left_alone_and_nothing_is_saved_over_it() {
    let temp = TempFolder::new("store");
    let folder = temp.path();
    std::fs::create_dir(folder.join(NAME)).unwrap();
    let before = snapshot(folder);
    let (store, found) = open(folder);
    assert!(matches!(found, Found::LeftAlone { .. }), "{found:?}");
    assert!(!store.can_save());
    assert!(!store.save(&note("over a folder")).unwrap());
    assert_eq!(snapshot(folder), before);

    let temp = TempFolder::new("store");
    let folder = temp.path();
    let path = folder.join(NAME);
    let locked = format!(r#"{{"dataVersion":{V},"data":{{"text":"locked"}}}}"#);
    std::fs::write(&path, &locked).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
    let (store, found) = open(folder);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert!(matches!(found, Found::LeftAlone { .. }), "{found:?}");
    assert!(!store.save(&note("over a locked file")).unwrap());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), locked);
}

/// The first data version. Data of it is older than this build's once a slice raises the version.
const FIRST_VERSION: u64 = 1;

/// How the tests' notes were stored in the first data version: their text under another name.
fn upgrade_note(from: u64, data: serde_json::Value) -> Option<Note> {
    assert_eq!(from, FIRST_VERSION, "asked to upgrade from version {from}");
    Some(note(data.get("words")?.as_str()?))
}

#[test]
fn older_data_is_upgraded_at_the_start_and_a_copy_of_it_is_kept() {
    let temp = TempFolder::new("store");
    let folder = temp.path();
    let older = format!(r#"{{ "dataVersion": {FIRST_VERSION}, "data": {{ "words": "kept" }} }}"#);
    std::fs::write(folder.join(NAME), &older).unwrap();

    let (store, found) = Store::open_upgrading(folder, NAME, upgrade_note);
    let copy = folder
        .join("set-aside")
        .join(format!("note-version-{FIRST_VERSION}-1.json"));
    assert_eq!(
        found,
        Found::Upgraded {
            data: note("kept"),
            copy: copy.clone()
        }
    );
    assert!(store.can_save());
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);

    // The upgrade is saved at the start, so the next start reads data of this version.
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join(NAME)).unwrap()).unwrap();
    assert_eq!(
        stored,
        serde_json::json!({ "dataVersion": V, "data": { "text": "kept" } })
    );
    assert_eq!(open(folder).1, Found::Data(note("kept")));
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);
}

#[test]
fn a_second_upgrade_keeps_the_first_copy() {
    let temp = TempFolder::new("store");
    let folder = temp.path();
    let first = format!(r#"{{ "dataVersion": {FIRST_VERSION}, "data": {{ "words": "one" }} }}"#);
    let second = format!(r#"{{ "dataVersion": {FIRST_VERSION}, "data": {{ "words": "two" }} }}"#);
    std::fs::write(folder.join(NAME), &first).unwrap();
    Store::open_upgrading(folder, NAME, upgrade_note);
    std::fs::write(folder.join(NAME), &second).unwrap();
    let (_, found) = Store::open_upgrading(folder, NAME, upgrade_note);

    let set_aside = folder.join("set-aside");
    let copy = |number: u32| set_aside.join(format!("note-version-{FIRST_VERSION}-{number}.json"));
    assert_eq!(
        found,
        Found::Upgraded {
            data: note("two"),
            copy: copy(2)
        }
    );
    assert_eq!(std::fs::read_to_string(copy(1)).unwrap(), first);
    assert_eq!(std::fs::read_to_string(copy(2)).unwrap(), second);
}

/// Review S3: when the upgraded data can't be saved, each start upgrades the file again, and keeps the one copy it
/// kept first rather than a new one each time.
#[test]
fn an_upgrade_that_cannot_be_saved_keeps_one_copy_however_often_it_starts() {
    let temp = TempFolder::new("store");
    let folder = temp.path();
    let older = format!(r#"{{ "dataVersion": {FIRST_VERSION}, "data": {{ "words": "kept" }} }}"#);
    std::fs::write(folder.join(NAME), &older).unwrap();
    let set_aside = folder.join("set-aside");
    std::fs::create_dir(&set_aside).unwrap();
    // The data's folder takes no new file, so the save fails; the set-aside folder still takes the copy.
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o500)).unwrap();

    let copy = set_aside.join(format!("note-version-{FIRST_VERSION}-1.json"));
    for start in 1..=3 {
        let (_, found) = Store::open_upgrading(folder, NAME, upgrade_note);
        assert_eq!(
            found,
            Found::Upgraded {
                data: note("kept"),
                copy: copy.clone()
            },
            "start {start}"
        );
    }
    let copies = std::fs::read_dir(&set_aside).unwrap().count();
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(copies, 1);
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);
    assert_eq!(std::fs::read_to_string(folder.join(NAME)).unwrap(), older);
}

#[test]
fn older_data_that_cannot_be_upgraded_is_set_aside() {
    let temp = TempFolder::new("store");
    let folder = temp.path();
    let older = format!(r#"{{ "dataVersion": {FIRST_VERSION}, "data": {{ "other": 1 }} }}"#);
    std::fs::write(folder.join(NAME), &older).unwrap();

    let (store, found) = Store::open_upgrading(folder, NAME, upgrade_note);
    let copy = folder.join("set-aside").join("note-unreadable-1.json");
    assert_eq!(found, Found::SetAside { copy: copy.clone() });
    assert!(store.can_save());
    assert_eq!(std::fs::read_to_string(copy).unwrap(), older);
    assert!(!folder.join(NAME).exists());
}

#[test]
fn a_fresh_start_sets_older_data_aside_without_upgrading_it() {
    let temp = TempFolder::new("store");
    let folder = temp.path();
    let older = format!(r#"{{ "dataVersion": {FIRST_VERSION}, "data": {{ "words": "old" }} }}"#);
    std::fs::write(folder.join(NAME), &older).unwrap();

    let (_, found) = Store::open_fresh::<Note>(folder, NAME);
    let copy = folder.join("set-aside").join("note-fresh-start-1.json");
    assert_eq!(found, Found::SetAside { copy: copy.clone() });
    assert_eq!(std::fs::read_to_string(copy).unwrap(), older);
    assert!(!folder.join(NAME).exists());
}
