//! The user's theme choice (BD-005): System, Light or Dark, kept between runs in a file of its own.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::appearance::Appearance;
use crate::store::{Found, Store};

/// The stored file that holds the theme choice.
pub const SETTINGS_FILE: &str = "settings.json";

/// The theme the user chose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Choice {
    /// Follows macOS's appearance.
    #[default]
    System,
    Light,
    Dark,
}

impl Choice {
    /// The theme the window shows for this choice while macOS's appearance is `macos`.
    pub fn shown(self, macos: Appearance) -> Appearance {
        match self {
            Choice::System => macos,
            Choice::Light => Appearance::Light,
            Choice::Dark => Appearance::Dark,
        }
    }

    /// The theme the app asks macOS to draw its own parts in: none for System, so they follow macOS.
    pub fn app_theme(self) -> Option<tauri::Theme> {
        match self {
            Choice::System => None,
            Choice::Light => Some(tauri::Theme::Light),
            Choice::Dark => Some(tauri::Theme::Dark),
        }
    }
}

/// What the settings file holds.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    theme: Choice,
}

/// The theme choice of one run, and where it is kept.
#[derive(Debug)]
pub struct ThemeChoice {
    store: Option<Store>,
    choice: Choice,
}

impl ThemeChoice {
    /// Reads the choice kept in `folder`. With no folder, nothing stored or nothing readable, the choice is System.
    /// With `fresh`, the stored choice is set aside first.
    pub fn start(folder: Option<&Path>, fresh: bool) -> ThemeChoice {
        let Some(folder) = folder else {
            return ThemeChoice {
                store: None,
                choice: Choice::System,
            };
        };
        // The settings file is new in data version 2, so there is no older one to upgrade.
        let (store, found) = if fresh {
            Store::open_fresh::<Settings>(folder, SETTINGS_FILE)
        } else {
            Store::open::<Settings>(folder, SETTINGS_FILE)
        };
        let choice = match found {
            Found::Data(settings) | Found::Upgraded { data: settings, .. } => settings.theme,
            Found::Nothing
            | Found::SetAside { .. }
            | Found::Newer { .. }
            | Found::LeftAlone { .. } => Choice::System,
        };
        ThemeChoice {
            store: Some(store),
            choice,
        }
    }

    /// The current choice.
    pub fn choice(&self) -> Choice {
        self.choice
    }

    /// Makes `choice` the current one, then saves it. A choice that can't be saved still applies for this run, and
    /// the user sees no message.
    pub fn choose(&mut self, choice: Choice) {
        self.choice = choice;
        if let Some(store) = &self.store
            && let Err(err) = store.save(&Settings { theme: choice })
        {
            eprintln!("E6 Code couldn't save the theme choice: {err}");
        }
    }
}
