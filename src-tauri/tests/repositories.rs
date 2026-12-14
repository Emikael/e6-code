//! Checks the repository list on its own: the colours repositories get, the order, which one is open, and what a
//! restart keeps. Each test keeps the app's data in a temporary folder it creates. The repositories' folders need not
//! exist for the list, unless a test says so.

mod common;

use std::path::{Path, PathBuf};

use common::{TempFolder, snapshot};
use e6_code::repositories::{Added, Colour, REPOSITORIES_FILE, Repositories};
use e6_code::store::{DATA_VERSION, SET_ASIDE_FOLDER};
use e6_code::worktree::{Filter, FilterKey};
use serde_json::json;

use Colour::{Bronze, Cobalt, Copper, Ocean, Olive, Orchid, Rose, Teal};

/// The 8 repository colours in the order design §5.2 gives them.
const ORDER: [Colour; 8] = [Ocean, Copper, Olive, Orchid, Bronze, Teal, Rose, Cobalt];

fn load(data: &Path) -> Repositories {
    Repositories::load(data, false)
}

fn folder(number: usize) -> PathBuf {
    PathBuf::from(format!("/Users/someone/code/project-{number}"))
}

fn add_all(list: &mut Repositories, count: usize) {
    for number in 0..count {
        list.add(folder(number))
            .expect("the test list can be saved");
    }
}

fn colours(list: &Repositories) -> Vec<Colour> {
    list.list()
        .iter()
        .map(|repository| repository.colour)
        .collect()
}

fn paths(list: &Repositories) -> Vec<PathBuf> {
    list.list()
        .iter()
        .map(|repository| repository.path.clone())
        .collect()
}

/// Stores `data` as the list's file, under this data version.
fn store(data: &Path, list: serde_json::Value) {
    let file = json!({ "dataVersion": DATA_VERSION, "data": list });
    std::fs::write(data.join(REPOSITORIES_FILE), file.to_string()).unwrap();
}

fn stored(colours: &[&str], open: serde_json::Value) -> serde_json::Value {
    let repositories: Vec<_> = colours
        .iter()
        .enumerate()
        .map(|(number, colour)| json!({ "path": folder(number), "colour": colour }))
        .collect();
    json!({ "repositories": repositories, "open": open })
}

#[test]
fn with_no_stored_list_there_is_no_repository_and_none_is_open() {
    let data = TempFolder::new("repositories-none");
    let list = load(data.path());
    assert!(list.list().is_empty());
    assert_eq!(list.open(), None);
    assert!(snapshot(data.path()).is_empty(), "loading wrote a file");
}

#[test]
fn repositories_added_one_after_another_get_the_colours_in_order_then_the_least_used_first_in_order()
 {
    let data = TempFolder::new("repositories-colours");
    let mut list = load(data.path());
    add_all(&mut list, 17);
    let mut expected = ORDER.to_vec();
    expected.extend(ORDER);
    expected.push(Ocean);
    assert_eq!(colours(&list), expected);
    assert_eq!(
        colours(&list)[8],
        Ocean,
        "the ninth gets the first colour again"
    );
}

#[test]
fn a_colour_no_repository_uses_comes_before_the_next_in_order() {
    let data = TempFolder::new("repositories-unused");
    store(data.path(), stored(&["ocean", "olive"], json!(null)));
    let mut list = load(data.path());
    list.add(folder(10)).unwrap();
    list.add(folder(11)).unwrap();
    list.add(folder(12)).unwrap();
    assert_eq!(colours(&list), [Ocean, Olive, Copper, Orchid, Bronze]);
}

#[test]
fn with_every_colour_in_use_the_least_used_one_comes_first_in_order() {
    let data = TempFolder::new("repositories-least-used");
    let all = [
        "ocean", "copper", "olive", "orchid", "bronze", "teal", "rose", "cobalt",
    ];
    let mut used: Vec<&str> = all.to_vec();
    used.extend(["ocean", "copper", "orchid"]);
    store(data.path(), stored(&used, json!(null)));
    let mut list = load(data.path());
    list.add(folder(20)).unwrap();
    list.add(folder(21)).unwrap();
    assert_eq!(colours(&list)[11..], [Olive, Bronze]);
}

#[test]
fn each_repository_keeps_its_colour_and_place_after_a_restart() {
    let data = TempFolder::new("repositories-restart");
    let mut list = load(data.path());
    add_all(&mut list, 9);
    let before = (paths(&list), colours(&list));
    drop(list);
    let list = load(data.path());
    assert_eq!((paths(&list), colours(&list)), before);
}

#[test]
fn a_repository_added_last_is_open() {
    let data = TempFolder::new("repositories-added-open");
    let mut list = load(data.path());
    add_all(&mut list, 3);
    assert_eq!(list.open(), Some(2));
    assert_eq!(list.add(folder(3)).unwrap(), Added::New(3));
    assert_eq!(list.open(), Some(3));
}

#[test]
fn after_a_restart_the_one_open_at_quit_is_open() {
    let data = TempFolder::new("repositories-open-at-quit");
    let mut list = load(data.path());
    add_all(&mut list, 3);
    assert!(list.open_at(1).unwrap(), "opening another one saves it");
    assert_eq!(list.open(), Some(1));
    drop(list);
    let list = load(data.path());
    assert_eq!(list.open(), Some(1));
    assert_eq!(paths(&list), [folder(0), folder(1), folder(2)]);
}

#[test]
fn when_the_open_one_cannot_be_told_the_first_one_is_open() {
    for open in [
        json!(null),
        json!("/Users/someone/code/not-in-the-list"),
        json!(12),
    ] {
        let data = TempFolder::new("repositories-open-unknown");
        let mut list = stored(&["ocean", "copper"], json!(null));
        list["open"] = open.clone();
        store(data.path(), list);
        let list = load(data.path());
        assert_eq!(list.list().len(), 2, "open: {open}");
        assert_eq!(list.open(), Some(0), "open: {open}");
    }
}

#[test]
fn a_repository_whose_folder_is_gone_at_start_is_still_listed_in_place_with_its_colour() {
    let data = TempFolder::new("repositories-gone-data");
    let folders = TempFolder::new("repositories-gone-folders");
    let mut list = load(data.path());
    for name in ["first", "second", "third"] {
        let path = folders.path().join(name);
        std::fs::create_dir(&path).unwrap();
        list.add(path).unwrap();
    }
    let before = (paths(&list), colours(&list));
    drop(list);
    std::fs::remove_dir(folders.path().join("second")).unwrap();
    let list = load(data.path());
    assert_eq!((paths(&list), colours(&list)), before);
    assert_eq!(list.open(), Some(2));
}

#[test]
fn the_list_is_stored_under_this_data_version_with_paths_colours_and_the_open_one() {
    let data = TempFolder::new("repositories-format");
    let mut list = load(data.path());
    add_all(&mut list, 2);
    list.open_at(0).unwrap();
    let file: serde_json::Value =
        serde_json::from_slice(&std::fs::read(data.path().join(REPOSITORIES_FILE)).unwrap())
            .unwrap();
    assert_eq!(
        file,
        json!({
            "dataVersion": DATA_VERSION,
            "data": {
                "repositories": [
                    { "path": folder(0), "colour": "ocean" },
                    { "path": folder(1), "colour": "copper" },
                ],
                "open": folder(0),
            },
        })
    );
}

#[test]
fn a_repository_that_cannot_be_saved_over_newer_data_is_not_added() {
    let data = TempFolder::new("repositories-newer");
    let newer =
        json!({ "dataVersion": DATA_VERSION + 1, "data": { "anything": true } }).to_string();
    std::fs::write(data.path().join(REPOSITORIES_FILE), &newer).unwrap();
    let mut list = load(data.path());
    assert!(list.list().is_empty(), "newer data gives first run");
    assert!(list.add(folder(0)).is_err());
    assert!(list.list().is_empty());
    assert_eq!(list.open(), None);
    assert_eq!(
        std::fs::read_to_string(data.path().join(REPOSITORIES_FILE)).unwrap(),
        newer
    );
}

#[test]
fn a_repository_whose_save_fails_is_not_added_also_after_a_restart() {
    use std::os::unix::fs::PermissionsExt;
    let data = TempFolder::new("repositories-save-fails");
    let mut list = load(data.path());
    add_all(&mut list, 1);
    let before = snapshot(data.path());
    std::fs::set_permissions(data.path(), std::fs::Permissions::from_mode(0o555)).unwrap();
    let added = list.add(folder(1));
    std::fs::set_permissions(data.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(added.is_err(), "the save into a read-only folder failed");
    assert_eq!(paths(&list), [folder(0)]);
    assert_eq!(list.open(), Some(0));
    assert_eq!(snapshot(data.path()), before);
    drop(list);
    assert_eq!(paths(&load(data.path())), [folder(0)]);
}

#[test]
fn unreadable_data_is_set_aside_and_the_app_starts_with_no_repository() {
    let data = TempFolder::new("repositories-unreadable");
    std::fs::write(data.path().join(REPOSITORIES_FILE), "{ not json").unwrap();
    let list = load(data.path());
    assert!(list.list().is_empty());
    assert!(!data.path().join(REPOSITORIES_FILE).exists());
    assert!(data.path().join(SET_ASIDE_FOLDER).is_dir());
}

#[test]
fn a_fresh_start_sets_the_list_aside() {
    let data = TempFolder::new("repositories-fresh");
    let mut list = load(data.path());
    add_all(&mut list, 2);
    drop(list);
    let list = Repositories::load(data.path(), true);
    assert!(list.list().is_empty());
    assert!(!data.path().join(REPOSITORIES_FILE).exists());
}

#[test]
fn a_held_folder_is_found_by_its_path_through_a_symbolic_link_and_in_other_letter_case() {
    let data = TempFolder::new("repositories-identity-data");
    let folders = TempFolder::new("repositories-identity-folders");
    let held = folders.path().join("Factory-App");
    std::fs::create_dir(&held).unwrap();
    let other = folders.path().join("other");
    std::fs::create_dir(&other).unwrap();
    std::os::unix::fs::symlink(&held, folders.path().join("link")).unwrap();
    let mut list = load(data.path());
    list.add(other.clone()).unwrap();
    list.add(held.clone()).unwrap();
    assert_eq!(list.position_of(&held), Some(1));
    assert_eq!(list.position_of(&folders.path().join("link")), Some(1));
    let other_case = folders.path().join("factory-app");
    assert!(
        other_case.is_dir(),
        "the temporary folder's disk ignores letter case"
    );
    assert_eq!(list.position_of(&other_case), Some(1));
    assert_eq!(list.position_of(&other), Some(0));
    assert_eq!(list.position_of(folders.path()), None);
}

#[test]
fn a_held_folder_added_again_is_not_added_twice_and_nothing_is_saved() {
    let data = TempFolder::new("repositories-held-again-data");
    let folders = TempFolder::new("repositories-held-again-folders");
    let held = folders.path().join("notes");
    std::fs::create_dir(&held).unwrap();
    let other = folders.path().join("other");
    std::fs::create_dir(&other).unwrap();
    let link = folders.path().join("link");
    std::os::unix::fs::symlink(&held, &link).unwrap();
    let mut list = load(data.path());
    list.add(held.clone()).unwrap();
    list.add(other.clone()).unwrap();
    let before = snapshot(data.path());
    for again in [held.clone(), link, folders.path().join("NOTES")] {
        list.add(again.clone())
            .unwrap_or_else(|err| panic!("{again:?}: {err}"));
        assert_eq!(paths(&list), [held.clone(), other.clone()], "{again:?}");
        assert_eq!(colours(&list), [Ocean, Copper], "{again:?}");
        assert_eq!(list.open(), Some(1), "{again:?}");
    }
    assert_eq!(snapshot(data.path()), before, "adding a held folder saved");
}

#[test]
fn a_held_folder_that_is_gone_is_still_found_by_its_path() {
    let data = TempFolder::new("repositories-identity-gone");
    let mut list = load(data.path());
    list.add(folder(0)).unwrap();
    assert_eq!(list.position_of(&folder(0)), Some(0));
    assert_eq!(list.position_of(&folder(1)), None);
}

#[test]
fn a_repository_is_shown_under_its_folder_name() {
    let data = TempFolder::new("repositories-name");
    let mut list = load(data.path());
    list.add(PathBuf::from("/Users/someone/code/factory-app"))
        .unwrap();
    assert_eq!(list.list()[0].name(), "factory-app");
}

/// BD-005, "Shared pieces": the repository list stored by BD-003's data version 2 is upgraded to this data version at
/// the start. The list, its colours and the open one stay, and a copy of the file is kept as it was.
#[test]
fn a_list_stored_by_data_version_2_is_upgraded_and_kept() {
    let data = TempFolder::new("repositories-version-2");
    let older = json!({ "dataVersion": 2, "data": stored(&["teal", "rose"], json!(folder(1))) })
        .to_string();
    std::fs::write(data.path().join(REPOSITORIES_FILE), &older).unwrap();

    let list = load(data.path());
    assert_eq!(paths(&list), vec![folder(0), folder(1)]);
    assert_eq!(colours(&list), vec![Teal, Rose]);
    assert_eq!(list.open(), Some(1));
    let copy = data
        .path()
        .join(SET_ASIDE_FOLDER)
        .join("repositories-version-2-1.json");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);
    let file: serde_json::Value =
        serde_json::from_slice(&std::fs::read(data.path().join(REPOSITORIES_FILE)).unwrap())
            .unwrap();
    assert_eq!(file["dataVersion"], DATA_VERSION);
    assert_eq!(paths(&load(data.path())), vec![folder(0), folder(1)]);
}

/// Removes the repository of `folder(number)`, which the list holds.
fn remove(list: &mut Repositories, number: usize) {
    assert!(
        list.remove(&folder(number))
            .expect("the test list can be saved"),
        "the list held project-{number}"
    );
}

#[test]
fn removing_the_open_repository_opens_the_next_one_or_the_one_above_the_last() {
    let data = TempFolder::new("repositories-remove-open");
    let mut list = load(data.path());
    add_all(&mut list, 4);
    list.open_at(1).unwrap();
    remove(&mut list, 1);
    assert_eq!(paths(&list), [folder(0), folder(2), folder(3)]);
    assert_eq!(list.open(), Some(1), "the next one, project-2, opens");
    list.open_at(2).unwrap();
    remove(&mut list, 3);
    assert_eq!(
        list.open(),
        Some(1),
        "the last went: the one above, project-2, opens"
    );
    assert_eq!(paths(&list)[1], folder(2));
}

#[test]
fn removing_another_repository_keeps_the_open_one_open() {
    let data = TempFolder::new("repositories-remove-other");
    let mut list = load(data.path());
    add_all(&mut list, 3);
    list.open_at(1).unwrap();
    remove(&mut list, 0);
    assert_eq!(list.open(), Some(0));
    assert_eq!(
        paths(&list)[0],
        folder(1),
        "project-1 stays open, one place up"
    );
    remove(&mut list, 2);
    assert_eq!(list.open(), Some(0));
    assert_eq!(paths(&list), [folder(1)]);
}

#[test]
fn removing_the_only_repository_leaves_none_open() {
    let data = TempFolder::new("repositories-remove-only");
    let mut list = load(data.path());
    add_all(&mut list, 1);
    remove(&mut list, 0);
    assert!(list.list().is_empty());
    assert_eq!(list.open(), None);
    drop(list);
    let list = load(data.path());
    assert!(list.list().is_empty(), "first run after a restart too");
}

#[test]
fn a_removed_repositorys_colour_is_free_for_the_next_one_added() {
    let data = TempFolder::new("repositories-remove-colour");
    let mut list = load(data.path());
    add_all(&mut list, 3);
    remove(&mut list, 1);
    assert_eq!(colours(&list), [Ocean, Olive]);
    list.add(folder(10)).unwrap();
    assert_eq!(colours(&list), [Ocean, Olive, Copper], "copper was freed");
}

#[test]
fn a_removal_is_kept_after_a_restart_with_the_open_one() {
    let data = TempFolder::new("repositories-remove-restart");
    let mut list = load(data.path());
    add_all(&mut list, 3);
    remove(&mut list, 2);
    let before = (paths(&list), colours(&list), list.open());
    drop(list);
    let list = load(data.path());
    assert_eq!((paths(&list), colours(&list), list.open()), before);
    assert_eq!(list.open(), Some(1));
}

#[test]
fn a_folder_the_list_does_not_hold_is_not_removed_and_nothing_is_saved() {
    let data = TempFolder::new("repositories-remove-unheld");
    let mut list = load(data.path());
    add_all(&mut list, 2);
    let before = snapshot(data.path());
    assert!(!list.remove(&folder(5)).unwrap());
    assert_eq!(paths(&list), [folder(0), folder(1)]);
    assert_eq!(snapshot(data.path()), before);
}

#[test]
fn a_repository_whose_removal_cannot_be_saved_stays_also_after_a_restart() {
    use std::os::unix::fs::PermissionsExt;
    let data = TempFolder::new("repositories-remove-fails");
    let mut list = load(data.path());
    add_all(&mut list, 2);
    let before = snapshot(data.path());
    std::fs::set_permissions(data.path(), std::fs::Permissions::from_mode(0o555)).unwrap();
    let removed = list.remove(&folder(1));
    std::fs::set_permissions(data.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(removed.is_err(), "the save into a read-only folder failed");
    assert_eq!(paths(&list), [folder(0), folder(1)]);
    assert_eq!(list.open(), Some(1));
    assert_eq!(snapshot(data.path()), before);
    drop(list);
    assert_eq!(paths(&load(data.path())), [folder(0), folder(1)]);
}

/// A filter of the driver `tool`.
fn filter(key: FilterKey, command: &str) -> Filter {
    Filter {
        driver: "tool".to_owned(),
        key,
        command: command.to_owned(),
    }
}

/// BD-012, "File filters": a yes for a repository's filters is kept with the list, each with its filter's name, kind
/// and command. A yes for a filter's new command takes the place of the one for its old command.
#[test]
fn a_yes_for_a_repositorys_filters_is_kept_with_their_commands() {
    let data = TempFolder::new("repositories-agree");
    let mut list = load(data.path());
    add_all(&mut list, 2);
    assert!(list.agreed(&folder(0)).is_empty());
    let clean = filter(FilterKey::Clean, "/usr/local/bin/tool clean %f");
    let smudge = filter(FilterKey::Smudge, "/usr/local/bin/tool smudge %f");
    assert!(list.agree(&folder(0), vec![clean.clone()]).unwrap());
    assert!(list.agree(&folder(0), vec![smudge.clone()]).unwrap());
    assert_eq!(list.agreed(&folder(0)), [clean.clone(), smudge.clone()]);
    assert_eq!(
        load(data.path()).agreed(&folder(0)),
        [clean.clone(), smudge.clone()]
    );
    assert!(load(data.path()).agreed(&folder(1)).is_empty());

    let before = snapshot(data.path());
    assert!(
        !list.agree(&folder(0), vec![smudge.clone()]).unwrap(),
        "the same yes again"
    );
    assert!(
        !list.agree(&folder(2), vec![clean.clone()]).unwrap(),
        "a repository the list doesn't hold"
    );
    assert_eq!(
        snapshot(data.path()),
        before,
        "a yes that changes nothing saved"
    );

    let changed = filter(FilterKey::Smudge, "/usr/local/bin/tool smudge --fast %f");
    assert!(list.agree(&folder(0), vec![changed.clone()]).unwrap());
    assert_eq!(
        load(data.path()).agreed(&folder(0)),
        [clean.clone(), changed.clone()]
    );
}

/// A yes that can't be saved changes nothing.
#[test]
fn a_yes_that_cannot_be_saved_changes_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let data = TempFolder::new("repositories-agree-not-saved");
    let mut list = load(data.path());
    add_all(&mut list, 1);
    std::fs::set_permissions(data.path(), std::fs::Permissions::from_mode(0o555)).unwrap();
    let agreed = list.agree(&folder(0), vec![filter(FilterKey::Clean, "/bin/cat")]);
    std::fs::set_permissions(data.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(agreed.is_err());
    assert!(list.agreed(&folder(0)).is_empty());
    assert!(load(data.path()).agreed(&folder(0)).is_empty());
}

/// BD-012 criterion 25: removing a repository forgets the yes for its filters. Added again, it has none, and the
/// other repositories keep theirs.
#[test]
fn removing_a_repository_forgets_the_yes_for_its_filters() {
    let data = TempFolder::new("repositories-agree-remove");
    let mut list = load(data.path());
    add_all(&mut list, 2);
    let command = "/usr/local/bin/tool smudge %f";
    assert!(
        list.agree(&folder(1), vec![filter(FilterKey::Smudge, command)])
            .unwrap()
    );
    assert!(
        list.agree(&folder(0), vec![filter(FilterKey::Clean, "/bin/cat")])
            .unwrap()
    );
    remove(&mut list, 1);
    let file = std::fs::read_to_string(data.path().join(REPOSITORIES_FILE)).unwrap();
    assert!(
        !file.contains(command),
        "the removed repository's yes is still stored"
    );
    list.add(folder(1)).unwrap();
    assert!(list.agreed(&folder(1)).is_empty());
    assert!(load(data.path()).agreed(&folder(1)).is_empty());
    assert_eq!(
        load(data.path()).agreed(&folder(0)),
        [filter(FilterKey::Clean, "/bin/cat")]
    );
}

/// BD-012 criterion 25: this slice takes data version 4, after BD-005's 3. The list stored by version 3 is upgraded at
/// the start: the list, its colours and the open one stay, no repository has a yes yet, and a copy of the file is kept
/// as it was.
#[test]
fn a_list_stored_by_data_version_3_is_upgraded_and_kept() {
    let data = TempFolder::new("repositories-version-3");
    let older = json!({ "dataVersion": 3, "data": stored(&["teal", "rose"], json!(folder(1))) })
        .to_string();
    std::fs::write(data.path().join(REPOSITORIES_FILE), &older).unwrap();

    let list = load(data.path());
    assert_eq!(paths(&list), vec![folder(0), folder(1)]);
    assert_eq!(colours(&list), vec![Teal, Rose]);
    assert_eq!(list.open(), Some(1));
    assert!(list.agreed(&folder(0)).is_empty() && list.agreed(&folder(1)).is_empty());
    let copy = data
        .path()
        .join(SET_ASIDE_FOLDER)
        .join("repositories-version-3-1.json");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);
    let file: serde_json::Value =
        serde_json::from_slice(&std::fs::read(data.path().join(REPOSITORIES_FILE)).unwrap())
            .unwrap();
    assert_eq!(file["dataVersion"], DATA_VERSION);
    assert_eq!(paths(&load(data.path())), vec![folder(0), folder(1)]);
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), older);
}
