//! The window's own background (BD-002, "No flash"): the current appearance's `bg-base`, so no white or empty area
//! shows before the page draws or while the window is resized.
//!
//! The colours come from the shared set, the style sheet the page uses, read when the core is compiled. So the core
//! holds no colour value of its own, and a change to the shared set reaches the window too.

/// The shared set of colours and values.
const SHARED_SET: &str = include_str!("../../src/theme/values.css");

/// The macOS appearance the window draws in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
}

impl Appearance {
    /// The selector of the appearance's block in the shared set. It matches the block whether or not the selector names
    /// the root first.
    fn selector(self) -> &'static str {
        match self {
            Self::Light => r#"[data-appearance="light"]"#,
            Self::Dark => r#"[data-appearance="dark"]"#,
        }
    }
}

impl From<tauri::Theme> for Appearance {
    fn from(theme: tauri::Theme) -> Self {
        match theme {
            tauri::Theme::Dark => Self::Dark,
            _ => Self::Light,
        }
    }
}

/// The window's background in an appearance, as red, green and blue: its `bg-base` in the shared set.
pub fn window_background(appearance: Appearance) -> Option<[u8; 3]> {
    shared_colour(SHARED_SET, appearance, "bg-base")
}

/// A colour role's value in an appearance's block of a style sheet laid out like the shared set, as red, green and
/// blue. Only a value written as six hex digits is read; any other value, or a missing role, gives nothing.
pub fn shared_colour(set: &str, appearance: Appearance, role: &str) -> Option<[u8; 3]> {
    let start = set.find(&format!("{} {{", appearance.selector()))?;
    let block = &set[start..];
    let block = &block[..block.find('}')?];
    let name = format!("--e6-{role}:");
    let value = block
        .lines()
        .find_map(|line| line.trim().strip_prefix(name.as_str()))?;
    let digits = value.trim().strip_suffix(';')?.trim().strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}
