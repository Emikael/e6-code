//! The user's agents and whether the user has chosen how to start (BD-010), kept between runs in `agents.json` in the
//! app's data folder (see `store`). The agents and the choice are one file, so a start saves both or neither:
//!
//! ```json
//! {
//!   "dataVersion": 4,
//!   "data": {
//!     "chosen": true,
//!     "agents": [
//!       { "name": "Builder", "role": "Builds features", "tool": "codex", "look": { "character": 1, "colour": "hue-250" } }
//!     ]
//!   }
//! }
//! ```
//!
//! With no file, from a start before this slice or a fresh one, nothing is chosen. Nothing about a tool's sign-in, a
//! model, a key or a token is kept.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::looks::Look;
use super::offer::Offer;
use crate::coding_tools::Runs;
use crate::store::{Found, Store};

/// The stored file that holds the agents.
pub const AGENTS_FILE: &str = "agents.json";

/// How the user starts on screen 5b.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Start {
    /// The ready-made team of five.
    Team,
    /// Builder alone.
    One,
}

/// One agent, as it is stored and as the page gets it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agent {
    pub name: String,
    /// May be empty.
    pub role: String,
    pub tool: Runs,
    pub look: Look,
}

/// An agent that a start would create: its tool is none while no tool can be given.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Proposed {
    pub name: &'static str,
    pub role: &'static str,
    pub tool: Option<Runs>,
    pub look: Look,
}

/// A member of a start: name, role, the tool of the team table and the look number.
type Member = (&'static str, &'static str, Runs, u8);

/// The ready-made team, in the order it is created.
const TEAM: [Member; 5] = [
    ("Builder", "Builds features", Runs::Codex, 1),
    ("Reviewer", "Reviews pull requests", Runs::ClaudeCode, 2),
    ("Fixer", "Fixes bugs", Runs::Codex, 3),
    ("Ops", "Dependencies and CI", Runs::ClaudeCode, 4),
    ("Scout", "Explores and plans", Runs::ClaudeCode, 5),
];

/// The one agent: Builder, with Codex in the table.
const ONE: [Member; 1] = [("Builder", "Builds, fixes and reviews", Runs::Codex, 1)];

/// The agents that `start` creates with the tools of `offer`.
pub fn proposed(start: Start, offer: Offer) -> Vec<Proposed> {
    let members: &[Member] = match start {
        Start::Team => &TEAM,
        Start::One => &ONE,
    };
    members
        .iter()
        .map(|&(name, role, table_tool, look)| Proposed {
            name,
            role,
            tool: offer.tool_for(table_tool),
            look: Look::numbered(look).expect("the starts use looks 1 to 5"),
        })
        .collect()
}

/// The stored form of the roster.
#[derive(Serialize, Deserialize)]
struct Stored {
    chosen: bool,
    agents: Vec<Agent>,
}

/// What a press of **Start** did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Started {
    /// The agents were created and the choice saved.
    Created,
    /// The choice was already made: nothing changed.
    AlreadyChosen,
    /// No tool can be given, or the tools have no answer yet: nothing changed.
    CantCreate,
    /// The save failed: nothing changed.
    NotSaved,
}

/// The agents and the choice, with the file that keeps them.
#[derive(Debug)]
pub struct Roster {
    store: Option<Store>,
    chosen: bool,
    agents: Vec<Agent>,
}

impl Roster {
    /// Reads the roster from `folder`, or starts with none chosen when there is no folder. A fresh start sets the file
    /// aside.
    pub fn load(folder: Option<&Path>, fresh: bool) -> Roster {
        let Some(folder) = folder else {
            return Roster {
                store: None,
                chosen: false,
                agents: Vec::new(),
            };
        };
        // New in data version 4: there is nothing older to upgrade.
        let (store, found) = if fresh {
            Store::open_fresh::<Stored>(folder, AGENTS_FILE, &[])
        } else {
            Store::open::<Stored>(folder, AGENTS_FILE)
        };
        let stored = match found {
            Found::Data(stored) | Found::Upgraded { data: stored, .. } => Some(stored),
            Found::Nothing
            | Found::SetAside { .. }
            | Found::Newer { .. }
            | Found::LeftAlone { .. } => None,
        };
        let (chosen, agents) =
            stored.map_or((false, Vec::new()), |stored| (stored.chosen, stored.agents));
        Roster {
            store: Some(store),
            chosen,
            agents,
        }
    }

    /// Whether the user has chosen how to start, in this run or an earlier one.
    pub fn chosen(&self) -> bool {
        self.chosen
    }

    /// The agents in the order they were created.
    pub fn agents(&self) -> &[Agent] {
        &self.agents
    }

    /// Creates the agents of `start` with the tools of `offer` and records the choice, both or neither.
    pub fn start(&mut self, start: Start, offer: Offer) -> Started {
        if self.chosen {
            return Started::AlreadyChosen;
        }
        if !offer.can_create() {
            return Started::CantCreate;
        }
        let agents: Vec<Agent> = proposed(start, offer)
            .into_iter()
            .filter_map(|member| {
                Some(Agent {
                    name: member.name.to_owned(),
                    role: member.role.to_owned(),
                    tool: member.tool?,
                    look: member.look,
                })
            })
            .collect();
        let stored = Stored {
            chosen: true,
            agents,
        };
        let saved = self.store.as_ref().map(|store| store.save(&stored));
        match saved {
            Some(Ok(true)) => {
                self.chosen = true;
                self.agents = stored.agents;
                Started::Created
            }
            Some(Ok(false)) | None => Started::NotSaved,
            Some(Err(err)) => {
                eprintln!("E6 Code could not save the agents: {err}");
                Started::NotSaved
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    use serde_json::json;

    use super::*;
    use crate::store::DATA_VERSION;

    /// A temporary data folder, removed when dropped.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let path = std::env::temp_dir().join(format!(
                "e6-roster-{name}-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Folder(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn load(folder: &Folder) -> Roster {
        Roster::load(Some(&folder.0), false)
    }

    fn named(roster: &Roster) -> Vec<(&str, &str, Runs, Look)> {
        roster
            .agents()
            .iter()
            .map(|agent| {
                (
                    agent.name.as_str(),
                    agent.role.as_str(),
                    agent.tool,
                    agent.look,
                )
            })
            .collect()
    }

    fn look(number: u8) -> Look {
        Look::numbered(number).unwrap()
    }

    fn team_table() -> Vec<(&'static str, &'static str, Runs, Look)> {
        vec![
            ("Builder", "Builds features", Runs::Codex, look(1)),
            (
                "Reviewer",
                "Reviews pull requests",
                Runs::ClaudeCode,
                look(2),
            ),
            ("Fixer", "Fixes bugs", Runs::Codex, look(3)),
            ("Ops", "Dependencies and CI", Runs::ClaudeCode, look(4)),
            ("Scout", "Explores and plans", Runs::ClaudeCode, look(5)),
        ]
    }

    #[test]
    fn with_no_file_nothing_is_chosen_and_nothing_is_written() {
        let folder = Folder::new("none");
        let roster = load(&folder);
        assert!(!roster.chosen());
        assert!(roster.agents().is_empty());
        assert!(!folder.0.join(AGENTS_FILE).exists());
    }

    #[test]
    fn the_team_creates_five_agents_in_order_and_the_choice_stays_after_a_restart() {
        let folder = Folder::new("team");
        let mut roster = load(&folder);
        assert_eq!(roster.start(Start::Team, Offer::Table), Started::Created);
        assert!(roster.chosen());
        assert_eq!(named(&roster), team_table());

        let again = load(&folder);
        assert!(again.chosen());
        assert_eq!(named(&again), team_table());
    }

    #[test]
    fn one_agent_creates_builder_with_its_own_role_and_look_1() {
        let folder = Folder::new("one");
        let mut roster = load(&folder);
        assert_eq!(roster.start(Start::One, Offer::Table), Started::Created);
        let builder = vec![("Builder", "Builds, fixes and reviews", Runs::Codex, look(1))];
        assert_eq!(named(&roster), builder);
        assert_eq!(named(&load(&folder)), builder);
    }

    #[test]
    fn every_new_agent_gets_the_offered_tool() {
        let folder = Folder::new("every");
        let mut roster = load(&folder);
        assert_eq!(
            roster.start(Start::Team, Offer::Every(Runs::ClaudeCode)),
            Started::Created
        );
        assert!(
            roster
                .agents()
                .iter()
                .all(|agent| agent.tool == Runs::ClaudeCode)
        );

        let folder = Folder::new("every-one");
        let mut roster = load(&folder);
        roster.start(Start::One, Offer::Every(Runs::ClaudeCode));
        assert_eq!(roster.agents()[0].tool, Runs::ClaudeCode);
    }

    #[test]
    fn a_second_press_creates_nothing_more() {
        let folder = Folder::new("twice");
        let mut roster = load(&folder);
        roster.start(Start::Team, Offer::Table);
        assert_eq!(
            roster.start(Start::Team, Offer::Table),
            Started::AlreadyChosen
        );
        assert_eq!(
            roster.start(Start::One, Offer::Table),
            Started::AlreadyChosen
        );
        assert_eq!(roster.agents().len(), 5);
        assert_eq!(load(&folder).agents().len(), 5);
    }

    #[test]
    fn with_no_tool_to_give_nothing_is_created_or_saved() {
        let folder = Folder::new("no-tool");
        let mut roster = load(&folder);
        for offer in [Offer::Waiting, Offer::Nothing] {
            assert_eq!(roster.start(Start::Team, offer), Started::CantCreate);
            assert!(!roster.chosen());
            assert!(roster.agents().is_empty());
        }
        assert!(!folder.0.join(AGENTS_FILE).exists());
    }

    #[test]
    fn when_the_save_fails_no_agent_exists_and_nothing_is_chosen_also_after_a_restart() {
        let folder = Folder::new("fails");
        let mut roster = load(&folder);
        fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o555)).unwrap();
        assert_eq!(roster.start(Start::Team, Offer::Table), Started::NotSaved);
        assert!(!roster.chosen());
        assert!(roster.agents().is_empty());
        fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o755)).unwrap();

        assert!(!load(&folder).chosen());
        assert_eq!(roster.start(Start::Team, Offer::Table), Started::Created);
    }

    #[test]
    fn newer_data_is_left_alone_and_a_start_is_not_saved_over_it() {
        let folder = Folder::new("newer");
        let newer =
            json!({ "dataVersion": DATA_VERSION + 1, "data": { "future": true } }).to_string();
        fs::write(folder.0.join(AGENTS_FILE), &newer).unwrap();
        let mut roster = load(&folder);
        assert!(!roster.chosen());
        assert_eq!(roster.start(Start::Team, Offer::Table), Started::NotSaved);
        assert!(roster.agents().is_empty());
        assert_eq!(
            fs::read_to_string(folder.0.join(AGENTS_FILE)).unwrap(),
            newer
        );
    }

    #[test]
    fn the_choice_stays_made_after_every_agent_is_gone() {
        let folder = Folder::new("empty");
        let stored =
            json!({ "dataVersion": DATA_VERSION, "data": { "chosen": true, "agents": [] } });
        fs::write(folder.0.join(AGENTS_FILE), stored.to_string()).unwrap();
        let roster = load(&folder);
        assert!(roster.chosen());
        assert!(roster.agents().is_empty());
    }

    #[test]
    fn a_fresh_start_sets_the_agents_aside() {
        let folder = Folder::new("fresh");
        load(&folder).start(Start::Team, Offer::Table);
        let roster = Roster::load(Some(&folder.0), true);
        assert!(!roster.chosen());
        assert!(roster.agents().is_empty());
    }

    #[test]
    fn the_file_holds_only_names_roles_tools_looks_and_the_choice() {
        let folder = Folder::new("stored");
        load(&folder).start(Start::One, Offer::Every(Runs::ClaudeCode));
        let stored: serde_json::Value =
            serde_json::from_slice(&fs::read(folder.0.join(AGENTS_FILE)).unwrap()).unwrap();
        assert_eq!(
            stored,
            json!({
                "dataVersion": DATA_VERSION,
                "data": {
                    "chosen": true,
                    "agents": [{
                        "name": "Builder",
                        "role": "Builds, fixes and reviews",
                        "tool": "claudeCode",
                        "look": { "character": 1, "colour": "hue-250" }
                    }]
                }
            })
        );
    }

    #[test]
    fn the_proposed_agents_show_the_tools_they_would_get() {
        let tools = |start, offer| -> Vec<Option<Runs>> {
            proposed(start, offer)
                .iter()
                .map(|agent| agent.tool)
                .collect()
        };
        let names: Vec<_> = proposed(Start::Team, Offer::Table)
            .iter()
            .map(|agent| (agent.name, agent.role, agent.tool.unwrap(), agent.look))
            .collect();
        assert_eq!(names, team_table());
        assert_eq!(tools(Start::Team, Offer::Nothing), vec![None; 5]);
        assert_eq!(tools(Start::One, Offer::Table), vec![Some(Runs::Codex)]);
        assert_eq!(
            tools(Start::One, Offer::Every(Runs::ClaudeCode)),
            vec![Some(Runs::ClaudeCode)]
        );
        assert_eq!(proposed(Start::One, Offer::Waiting)[0].name, "Builder");
    }
}
