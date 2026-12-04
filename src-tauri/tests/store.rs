//! Checks how stored data is read and saved, in temporary folders the tests create.

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use common::{TempFolder, snapshot};
use e6_code::store::{DATA_VERSION, Found, Store, Upgrade};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Note {
    text: String,
}

const NAME: &str = "note.json";

fn note(text: &str) -> Note {
    Note {
        text: text.to_owned(),
    }
}

fn open(folder: &Path) -> (Store, Found<Note>) {
    Store::open(folder, NAME)
}

/// The data version after this app's: data written by a later build.
const NEWER: u64 = DATA_VERSION + 1;

/// `sample` with `@current` and `@newer` replaced by this app's data version and the one after it.
fn versioned(sample: &str) -> String {
    sample
        .replace("@current", &DATA_VERSION.to_string())
        .replace("@newer", &NEWER.to_string())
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
        serde_json::json!({ "dataVersion": DATA_VERSION, "data": { "text": "second" } })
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
        "[]",
        "{}",
        r#"{ "data": { "text": "no version" } }"#,
        r#"{ "dataVersion": "1", "data": { "text": "version as text" } }"#,
        r#"{ "dataVersion": 0, "data": { "text": "version 0" } }"#,
        r#"{ "dataVersion": 1.5, "data": { "text": "version 1.5" } }"#,
        r#"{ "dataVersion": -2, "data": { "text": "negative version" } }"#,
        r#"{ "dataVersion": @current }"#,
        r#"{ "dataVersion": @current, "data": "not a note" }"#,
        r#"{ "dataVersion": @current, "data": { "text": 7 } }"#,
    ];
    for sample in samples.map(versioned) {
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
            versioned("{\"dataVersion\":@newer,\"data\":{\"text\":\"newer\"}}"),
        ),
        (
            NEWER,
            versioned(
                "{\n  \"data\": [1, 2, 3],\n  \"dataVersion\": @newer,\n  \"more\": true\n}\n",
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
    let sample = &versioned(sample);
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
            "{{\"data\":{}0{},\"dataVersion\":@newer}}",
            "{\"a\":".repeat(depth),
            "}".repeat(depth)
        )
    };
    let samples = [
        r#"{"dataVersion":@newer,"data":1e400}"#.to_owned(),
        r#"{"data":[-1e400,{"x":1e999}],"dataVersion":@newer}"#.to_owned(),
        format!(
            "{{\"dataVersion\":@newer,\"data\":{}{}}}",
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
        r#"{"dataVersion":@newer,"dataVersion":@current,"data":{}}"#,
        NEWER,
    );
    assert_left_alone_as_newer(
        r#"{"dataVersion":@current,"data":{},"dataVersion":@newer}"#,
        NEWER,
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
        r#"{"dataVersion":@newer.0,"data":{}}"#.to_owned(),
        r#"{"dataVersion":@newere0,"data":{}}"#.to_owned(),
        r#"{"dataVersion":@newer,"dataVersion":null,"data":{}}"#.to_owned(),
    ];
    for sample in set_aside.map(|sample| versioned(&sample)) {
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
        r#"{"dataVersion":@newer,"dataVersion":@newer.0,"data":{}}"#,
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
    let locked = versioned(r#"{"dataVersion":@current,"data":{"text":"locked"}}"#);
    std::fs::write(&path, &locked).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
    let (store, found) = open(folder);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert!(matches!(found, Found::LeftAlone { .. }), "{found:?}");
    assert!(!store.save(&note("over a locked file")).unwrap());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), locked);
}

/// An upgrade step for the tests: it adds `+` to the note's text, so the text tells how many steps ran.
fn add_plus(mut data: serde_json::Value) -> Option<serde_json::Value> {
    let text = data.get_mut("text")?;
    *text = format!("{}+", text.as_str()?).into();
    Some(data)
}

/// A step that finds the data can't be upgraded.
fn refuse(_: serde_json::Value) -> Option<serde_json::Value> {
    None
}

/// One `add_plus` step from each data version from 1 up to this app's, so data of any older version can be upgraded.
fn every_step() -> Vec<Upgrade> {
    (1..DATA_VERSION)
        .map(|from| Upgrade {
            from,
            step: add_plus,
        })
        .collect()
}

fn open_upgrading(folder: &Path, upgrades: &[Upgrade]) -> (Store, Found<Note>) {
    Store::open_upgrading(folder, NAME, upgrades)
}

/// The data versions before this app's. This slice raises the version, so there is at least one.
fn older_versions() -> Vec<u64> {
    let older: Vec<u64> = (1..DATA_VERSION).collect();
    assert!(
        !older.is_empty(),
        "data version {DATA_VERSION} has nothing older to upgrade"
    );
    older
}

/// BD-001: from the next data version on, older data is upgraded at the start, and a copy of it is kept as it was.
/// BD-003 is that next version. The copy goes into the set-aside folder, under a name no earlier copy has, and the
/// stored file then holds the upgraded data under this app's version.
#[test]
fn older_data_is_upgraded_at_the_start_and_a_copy_of_it_is_kept() {
    for from in older_versions() {
        let temp = TempFolder::new("store");
        let folder = temp.path();
        let bytes = format!("{{\"dataVersion\":{from},\"data\":{{\"text\":\"old\"}}}}");
        std::fs::write(folder.join(NAME), &bytes).unwrap();

        let (store, found) = open_upgrading(folder, &every_step());
        let upgraded = note(&format!(
            "old{}",
            "+".repeat((DATA_VERSION - from) as usize)
        ));
        let copy = folder
            .join("set-aside")
            .join(format!("note-version-{from}-1.json"));
        assert_eq!(
            found,
            Found::Upgraded {
                data: upgraded.clone(),
                from,
                copy: copy.clone()
            }
        );
        assert!(store.can_save());
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), bytes);
        let stored: serde_json::Value =
            serde_json::from_slice(&std::fs::read(folder.join(NAME)).unwrap()).unwrap();
        assert_eq!(
            stored,
            serde_json::json!({ "dataVersion": DATA_VERSION, "data": upgraded })
        );

        // The next start reads the upgraded data and makes no second copy.
        let before = snapshot(folder);
        assert_eq!(
            open_upgrading(folder, &every_step()).1,
            Found::Data(upgraded)
        );
        assert_eq!(snapshot(folder), before);
    }
}

#[test]
fn an_upgrade_copy_is_never_overwritten() {
    let from = older_versions()[0];
    let temp = TempFolder::new("store");
    let folder = temp.path();
    let set_aside = folder.join("set-aside");
    std::fs::create_dir(&set_aside).unwrap();
    let earlier = set_aside.join(format!("note-version-{from}-1.json"));
    std::fs::write(&earlier, b"earlier copy").unwrap();
    let bytes = format!("{{\"dataVersion\":{from},\"data\":{{\"text\":\"old\"}}}}");
    std::fs::write(folder.join(NAME), &bytes).unwrap();

    let (_, found) = open_upgrading(folder, &every_step());
    let copy = set_aside.join(format!("note-version-{from}-2.json"));
    assert!(
        matches!(&found, Found::Upgraded { copy: made, .. } if *made == copy),
        "{found:?}"
    );
    assert_eq!(std::fs::read(&earlier).unwrap(), b"earlier copy");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), bytes);
}

/// When the upgraded data can't be saved, the run still has it and the older file stays. Each later start upgrades it
/// again and keeps the one copy made the first time: a save that keeps failing doesn't add a copy at every start.
#[test]
fn an_upgrade_whose_save_fails_keeps_the_older_file_and_one_copy_until_a_save_works() {
    let from = older_versions()[0];
    let temp = TempFolder::new("store");
    let folder = temp.path();
    let set_aside = folder.join("set-aside");
    std::fs::create_dir(&set_aside).unwrap();
    let bytes = format!("{{\"dataVersion\":{from},\"data\":{{\"text\":\"old\"}}}}");
    std::fs::write(folder.join(NAME), &bytes).unwrap();
    let upgraded = note(&format!(
        "old{}",
        "+".repeat((DATA_VERSION - from) as usize)
    ));
    let copy = set_aside.join(format!("note-version-{from}-1.json"));
    let expected = Found::Upgraded {
        data: upgraded.clone(),
        from,
        copy: copy.clone(),
    };

    // A save writes a file of its own beside the stored one: a read-only folder refuses it.
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    let starts: Vec<_> = (0..3)
        .map(|_| open_upgrading(folder, &every_step()).1)
        .collect();
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    for found in starts {
        assert_eq!(found, expected);
    }
    assert_eq!(std::fs::read_to_string(folder.join(NAME)).unwrap(), bytes);
    let copies = || std::fs::read_dir(&set_aside).unwrap().count();
    assert_eq!(copies(), 1, "a failed save added copies");

    // Once a save works, the data is upgraded and saved, still with the one copy.
    assert_eq!(open_upgrading(folder, &every_step()).1, expected);
    assert_eq!(copies(), 1);
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), bytes);
    assert_eq!(
        open_upgrading(folder, &every_step()).1,
        Found::Data(upgraded)
    );
}

/// Older data that no step leads from, that a step refuses, or that the steps turn into something that isn't data of
/// this version, is unreadable: it is set aside, and the run starts with none.
#[test]
fn older_data_that_cannot_be_upgraded_is_set_aside() {
    let from = older_versions()[0];
    let bytes = format!("{{\"dataVersion\":{from},\"data\":{{\"text\":\"old\"}}}}");
    let not_a_note = format!("{{\"dataVersion\":{from},\"data\":{{\"words\":\"old\"}}}}");
    let refusing = vec![Upgrade { from, step: refuse }];
    let steps = every_step();
    let cases: [(&str, &[Upgrade]); 4] = [
        (&bytes, &[]),
        (&bytes, &refusing),
        (&not_a_note, &steps),
        (&bytes, &steps[1..]),
    ];
    for (sample, upgrades) in cases {
        let temp = TempFolder::new("store");
        let folder = temp.path();
        std::fs::write(folder.join(NAME), sample).unwrap();
        let (store, found) = open_upgrading(folder, upgrades);
        let copy = folder.join("set-aside").join("note-unreadable-1.json");
        assert_eq!(found, Found::SetAside { copy: copy.clone() }, "{sample}");
        assert!(store.can_save());
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), sample);
        assert!(!folder.join(NAME).exists());
    }
}

/// With no copy, no upgrade: older data that can't be copied stays where it is, byte for byte, and nothing is saved
/// over it.
#[test]
fn older_data_that_cannot_be_copied_is_left_alone() {
    let from = older_versions()[0];
    let temp = TempFolder::new("store");
    let folder = temp.path();
    std::fs::write(
        folder.join("set-aside"),
        b"a file where the folder would be",
    )
    .unwrap();
    let bytes = format!("{{\"dataVersion\":{from},\"data\":{{\"text\":\"old\"}}}}");
    std::fs::write(folder.join(NAME), &bytes).unwrap();
    let before = snapshot(folder);

    let (store, found) = open_upgrading(folder, &every_step());
    assert!(matches!(found, Found::LeftAlone { .. }), "{found:?}");
    assert!(!store.can_save());
    assert!(!store.save(&note("over older data")).unwrap());
    assert_eq!(snapshot(folder), before);
}
