//! BD-002, "No flash": the window's own background matches the current appearance before the page draws. It is the
//! appearance's `bg-base`, which the core reads from the shared set; here it is checked against the design's palette.

use std::path::Path;

use e6_code::appearance::{Appearance, shared_colour, window_background};
use serde_json::Value;

/// A colour role's value in a theme of `docs/design/colour/palette.json`, as red, green and blue.
fn palette_colour(theme: &str, role: &str) -> [u8; 3] {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/design/colour/palette.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
    let palette: Value = serde_json::from_str(&text).expect("the palette is not valid JSON");
    let hex = palette["themes"][theme]["colours"][role]["hex"]
        .as_str()
        .unwrap_or_else(|| panic!("the palette has no {role} in {theme}"));
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
    [channel(1), channel(3), channel(5)]
}

#[test]
fn the_window_background_is_bg_base_in_each_appearance() {
    assert_eq!(
        window_background(Appearance::Dark),
        Some(palette_colour("dark", "bg-base"))
    );
    assert_eq!(
        window_background(Appearance::Light),
        Some(palette_colour("light", "bg-base"))
    );
}

#[test]
fn the_appearance_is_the_window_theme() {
    assert_eq!(Appearance::from(tauri::Theme::Dark), Appearance::Dark);
    assert_eq!(Appearance::from(tauri::Theme::Light), Appearance::Light);
}

const SET: &str = r#"
:root {
  --e6-bg-base: #010203;
}

:root[data-appearance="dark"] {
  --e6-bg-base-deep: #212223;
  --e6-bg-base: #111213;
  --e6-bg-raised: var(--e6-bg-base);
}

:root[data-appearance="light"] {
  --e6-bg-base:   #F1f2F3 ;
  --e6-bg-raised: #fff;
}
"#;

#[test]
fn a_colour_is_read_from_its_appearance_block() {
    assert_eq!(
        shared_colour(SET, Appearance::Dark, "bg-base"),
        Some([0x11, 0x12, 0x13])
    );
    assert_eq!(
        shared_colour(SET, Appearance::Light, "bg-base"),
        Some([0xf1, 0xf2, 0xf3])
    );
}

#[test]
fn a_colour_that_is_missing_or_not_six_hex_digits_is_not_read() {
    assert_eq!(shared_colour(SET, Appearance::Dark, "bg-sunken"), None);
    assert_eq!(shared_colour(SET, Appearance::Dark, "bg-raised"), None);
    assert_eq!(shared_colour(SET, Appearance::Light, "bg-raised"), None);
    assert_eq!(shared_colour("", Appearance::Light, "bg-base"), None);
}
