//! BD-002, "Reduce Transparency": when the macOS setting is on, there are no glows and every glass value is a solid
//! surface colour. The page's style sheet does that under `:root[data-transparency="reduced"]`; the core marks the
//! page so before it draws, and again each time the setting changes while the app runs.

use std::path::Path;

use e6_code::transparency::transparency_script;

fn read(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()))
}

#[test]
fn with_the_setting_on_the_page_is_marked_reduced() {
    assert_eq!(
        transparency_script(true),
        r#"document.documentElement.dataset.transparency = "reduced";"#
    );
}

#[test]
fn with_the_setting_off_the_mark_is_removed() {
    assert_eq!(
        transparency_script(false),
        "delete document.documentElement.dataset.transparency;"
    );
}

/// `dataset.transparency` is the page's `data-transparency` attribute, the one the shared set reads.
#[test]
fn the_shared_set_reads_the_mark_the_core_sets() {
    assert!(read("../src/theme/values.css").contains(r#":root[data-transparency="reduced"] {"#));
}

/// The mark is in place before the page's own scripts run, and the core follows the setting while the app runs.
#[test]
fn the_core_marks_the_page_at_start_and_follows_changes() {
    let lib = read("src/lib.rs");
    assert!(
        lib.contains(".js_init_script(transparency::transparency_script("),
        "the page isn't marked before it draws"
    );
    assert!(
        lib.contains("transparency::follow_changes("),
        "the core doesn't follow the setting while the app runs"
    );
}
