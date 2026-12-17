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

/// The longest name, in characters, once the spaces at its ends are dropped.
pub const NAME_LIMIT: usize = 40;

/// The longest role, in characters, once the spaces at its ends are dropped.
pub const ROLE_LIMIT: usize = 80;

/// A name an agent may take: the spaces at its ends dropped, 1 to `NAME_LIMIT` characters, and no character that
/// draws nothing or turns the text's direction, so that every name shows as what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentName(String);

impl AgentName {
    /// `name` without the spaces at its ends, or `None` when that is empty, too long, or holds a hidden character.
    pub fn parse(name: &str) -> Option<AgentName> {
        let name = name.trim();
        let fits = !name.is_empty() && name.chars().count() <= NAME_LIMIT;
        (fits && !name.chars().any(hidden)).then(|| AgentName(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Whether `character` draws nothing or changes the direction of the text around it: control characters, the
/// direction marks (the Arabic letter mark among them), embeddings, overrides and isolates, the line and paragraph
/// separators, the soft hyphen, the combining grapheme joiner, the Khmer inherent vowels, the Mongolian vowel separator
/// and free variation selectors, the zero-width characters, the word joiner and invisible operators, the variation
/// selectors, the interlinear annotation marks, the musical format marks, the tags, the byte order mark, and the
/// Hangul fillers. Also exclude shorthand format controls and reserved invisible code points.
fn hidden(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{115F}'
                | '\u{1160}'
                | '\u{17B4}'
                | '\u{17B5}'
                | '\u{180B}'..='\u{180F}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{2060}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF0}'..='\u{FFFB}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0000}'..='\u{E0FFF}'
        )
}

/// `name` in the form two names are compared in: lower case, upper, then lower again, so that letters with more than
/// one form in a case, as s and ſ, σ and ς, or ß, ẞ and ss, meet.
fn folded(name: &str) -> String {
    name.to_lowercase().to_uppercase().to_lowercase()
}

/// One agent as it was when the user picked it, to be removed only if it is still exactly that.
#[derive(Clone, Debug)]
pub struct AgentKey(Agent);

/// What a change in Settings › Agents did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Changed {
    /// The change was saved, or there was nothing to change.
    Saved,
    /// The change isn't allowed, or names no agent: nothing changed.
    Refused,
    /// The save failed: nothing changed.
    NotSaved,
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

    /// Renames the agent `name` to `to`, unless another agent has that name.
    pub fn rename(&mut self, name: &str, to: &AgentName) -> Changed {
        let Some(at) = self.position(name) else {
            return Changed::Refused;
        };
        if self.taken(to.as_str(), Some(at)) {
            return Changed::Refused;
        }
        let mut agents = self.agents.clone();
        agents[at].name = to.as_str().to_owned();
        self.save(self.chosen, agents)
    }

    /// Gives the agent `name` the coding tool `tool`.
    pub fn set_tool(&mut self, name: &str, tool: Runs) -> Changed {
        let Some(at) = self.position(name) else {
            return Changed::Refused;
        };
        let mut agents = self.agents.clone();
        agents[at].tool = tool;
        self.save(self.chosen, agents)
    }

    /// The agent `name` as it is now, for `remove`.
    pub fn key(&self, name: &str) -> Option<AgentKey> {
        let at = self.position(name)?;
        Some(AgentKey(self.agents[at].clone()))
    }

    /// Removes the agent of `key` when it is unchanged since the key was taken; refused when it was renamed, given
    /// another tool or removed meanwhile. Its look is free again; the choice stays made.
    pub fn remove(&mut self, key: &AgentKey) -> Changed {
        let Some(at) = self.agents.iter().position(|agent| *agent == key.0) else {
            return Changed::Refused;
        };
        let mut agents = self.agents.clone();
        agents.remove(at);
        self.save(self.chosen, agents)
    }

    /// Adds an agent with the look `Look::next` gives, after the others, and records the choice.
    pub fn add(&mut self, name: &AgentName, role: &str, tool: Runs) -> Changed {
        if self.taken(name.as_str(), None) {
            return Changed::Refused;
        }
        let role = role.trim();
        if role.chars().count() > ROLE_LIMIT {
            return Changed::Refused;
        }
        let mut agents = self.agents.clone();
        agents.push(Agent {
            name: name.as_str().to_owned(),
            role: role.to_owned(),
            tool,
            look: Look::next(&self.looks()),
        });
        self.save(true, agents)
    }

    /// What **Add an agent** starts with when new agents get the tools of `offer`: the first team member after
    /// Builder whose name no agent has, in any case, or a blank agent with Builder's table tool once all four are used.
    pub fn next_member(&self, offer: Offer) -> Proposed {
        let look = Look::next(&self.looks());
        TEAM[1..]
            .iter()
            .find(|(name, ..)| !self.taken(name, None))
            .map_or(
                Proposed {
                    name: "",
                    role: "",
                    tool: offer.tool_for(TEAM[0].2),
                    look,
                },
                |&(name, role, table_tool, _)| Proposed {
                    name,
                    role,
                    tool: offer.tool_for(table_tool),
                    look,
                },
            )
    }

    fn position(&self, name: &str) -> Option<usize> {
        self.agents.iter().position(|agent| agent.name == name)
    }

    fn looks(&self) -> Vec<Look> {
        self.agents.iter().map(|agent| agent.look).collect()
    }

    /// Whether an agent other than the one at `except` has `name`, in any case.
    fn taken(&self, name: &str, except: Option<usize>) -> bool {
        let name = folded(name);
        self.agents
            .iter()
            .enumerate()
            .any(|(at, agent)| Some(at) != except && folded(&agent.name) == name)
    }

    /// Saves `chosen` and `agents`, and keeps them only when the save succeeded.
    fn save(&mut self, chosen: bool, agents: Vec<Agent>) -> Changed {
        let stored = Stored { chosen, agents };
        match self.store.as_ref().map(|store| store.save(&stored)) {
            Some(Ok(true)) => {
                self.chosen = stored.chosen;
                self.agents = stored.agents;
                Changed::Saved
            }
            Some(Ok(false)) | None => Changed::NotSaved,
            Some(Err(err)) => {
                eprintln!("E6 Code could not save the agents: {err}");
                Changed::NotSaved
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

    /// A rename as the page's command makes it: a text that is no name is refused before the roster sees it.
    fn rename(roster: &mut Roster, name: &str, to: &str) -> Changed {
        AgentName::parse(to).map_or(Changed::Refused, |to| roster.rename(name, &to))
    }

    /// An add as the page's command makes it.
    fn add(roster: &mut Roster, name: &str, role: &str, tool: Runs) -> Changed {
        AgentName::parse(name).map_or(Changed::Refused, |name| roster.add(&name, role, tool))
    }

    /// A removal of the agent `name` as it is now.
    fn remove(roster: &mut Roster, name: &str) -> Changed {
        roster
            .key(name)
            .map_or(Changed::Refused, |key| roster.remove(&key))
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

    /// A roster in `folder` after a start with `start`.
    fn started(folder: &Folder, start: Start) -> Roster {
        let mut roster = load(folder);
        assert_eq!(roster.start(start, Offer::Table), Started::Created);
        roster
    }

    fn names(roster: &Roster) -> Vec<&str> {
        roster
            .agents()
            .iter()
            .map(|agent| agent.name.as_str())
            .collect()
    }

    /// Criterion 12: a new name is saved without the spaces at its ends, and stays after a restart.
    #[test]
    fn a_rename_drops_the_spaces_at_the_ends_and_stays_after_a_restart() {
        let folder = Folder::new("rename");
        let mut roster = started(&folder, Start::Team);
        assert_eq!(rename(&mut roster, "Fixer", "  Mender \t"), Changed::Saved);
        assert_eq!(
            names(&roster),
            ["Builder", "Reviewer", "Mender", "Ops", "Scout"]
        );
        let again = load(&folder);
        assert_eq!(
            names(&again),
            ["Builder", "Reviewer", "Mender", "Ops", "Scout"]
        );
        assert_eq!(again.agents()[2].look, look(3));
        assert_eq!(again.agents()[2].role, "Fixes bugs");
    }

    /// Criterion 12: an agent's own name in other case is saved; an empty name, spaces, another agent's name in any
    /// case, a name over the limit and an agent that isn't there are refused.
    #[test]
    fn a_rename_is_refused_for_an_empty_used_or_long_name() {
        let folder = Folder::new("rename-refused");
        let mut roster = started(&folder, Start::Team);
        for to in ["", "   ", "reviewer", " OPS ", &"n".repeat(NAME_LIMIT + 1)] {
            assert_eq!(rename(&mut roster, "Fixer", to), Changed::Refused, "{to:?}");
        }
        assert_eq!(rename(&mut roster, "Nobody", "Mender"), Changed::Refused);
        assert_eq!(
            names(&load(&folder)),
            ["Builder", "Reviewer", "Fixer", "Ops", "Scout"]
        );

        assert_eq!(rename(&mut roster, "Fixer", "FIXER"), Changed::Saved);
        assert_eq!(
            rename(&mut roster, "FIXER", &"n".repeat(NAME_LIMIT)),
            Changed::Saved
        );
        assert_eq!(load(&folder).agents()[2].name, "n".repeat(NAME_LIMIT));
    }

    /// Criterion 13: a new tool is kept after a restart, and the look stays.
    #[test]
    fn a_new_tool_stays_after_a_restart_with_the_look() {
        let folder = Folder::new("tool");
        let mut roster = started(&folder, Start::Team);
        assert_eq!(roster.set_tool("Builder", Runs::ClaudeCode), Changed::Saved);
        let again = load(&folder);
        assert_eq!(again.agents()[0].tool, Runs::ClaudeCode);
        assert_eq!(again.agents()[0].look, look(1));
        assert_eq!(again.agents()[3].name, "Ops");
        assert_eq!(again.agents()[3].tool, Runs::ClaudeCode);
        assert_eq!(roster.set_tool("Ops", Runs::Codex), Changed::Saved);
        let switched = load(&folder);
        assert_eq!(switched.agents()[3].name, "Ops");
        assert_eq!(switched.agents()[3].tool, Runs::Codex);
        assert_eq!(roster.set_tool("Nobody", Runs::Codex), Changed::Refused);
    }

    /// Criteria 14 and 18: a removed agent is gone after a restart, the others keep their looks, the choice stays,
    /// and its look goes to the next agent.
    #[test]
    fn a_removed_agent_is_gone_after_a_restart_and_frees_its_look() {
        let folder = Folder::new("remove");
        let mut roster = started(&folder, Start::Team);
        assert_eq!(remove(&mut roster, "Reviewer"), Changed::Saved);
        assert_eq!(remove(&mut roster, "Reviewer"), Changed::Refused);
        let again = load(&folder);
        assert!(again.chosen());
        assert_eq!(names(&again), ["Builder", "Fixer", "Ops", "Scout"]);
        assert_eq!(again.agents()[1].look, look(3));
        assert_eq!(add(&mut roster, "Critic", "", Runs::Codex), Changed::Saved);
        assert_eq!(roster.agents()[4].look, look(2));

        // After every character and colour pair has been used, an appearance repeats.
        let many = Folder::new("remove-first-of-65");
        let mut full = started(&many, Start::One);
        for i in 1..=64 {
            assert_eq!(
                add(&mut full, &format!("Member {i}"), "", Runs::Codex),
                Changed::Saved
            );
        }
        let expected = full.agents()[1..].to_vec();
        assert_eq!(remove(&mut full, "Builder"), Changed::Saved);
        assert_eq!(full.agents(), expected);
        assert_eq!(load(&many).agents(), expected);

        let folder = Folder::new("remove-builder");
        let mut roster = started(&folder, Start::Team);
        remove(&mut roster, "Builder");
        add(&mut roster, "Maker", "Makes", Runs::Codex);
        assert_eq!(roster.agents()[4].look, look(1));
    }

    /// Criteria 15 and 18: an added agent comes last with the look of the picking rule, also after a restart. An
    /// empty role is accepted, and the name follows the rename's rules.
    #[test]
    fn an_added_agent_comes_last_with_the_next_look() {
        let folder = Folder::new("add");
        let mut roster = started(&folder, Start::Team);
        assert_eq!(
            add(&mut roster, " Critic ", "  ", Runs::ClaudeCode),
            Changed::Saved
        );
        let again = load(&folder);
        let critic = &again.agents()[5];
        assert_eq!(
            (
                critic.name.as_str(),
                critic.role.as_str(),
                critic.tool,
                critic.look
            ),
            ("Critic", "", Runs::ClaudeCode, look(6))
        );
        for name in ["", "  ", "critic", "SCOUT", &"n".repeat(NAME_LIMIT + 1)] {
            assert_eq!(
                add(&mut roster, name, "", Runs::Codex),
                Changed::Refused,
                "{name:?}"
            );
        }
        assert_eq!(
            add(
                &mut roster,
                "Long",
                &"r".repeat(ROLE_LIMIT + 1),
                Runs::Codex
            ),
            Changed::Refused
        );
        assert_eq!(
            add(&mut roster, "Long", &"r".repeat(ROLE_LIMIT), Runs::Codex),
            Changed::Saved
        );
        assert_eq!(load(&folder).agents().len(), 7);

        let folder = Folder::new("add-one");
        let mut roster = started(&folder, Start::One);
        add(&mut roster, "Second", "", Runs::Codex);
        assert_eq!(roster.agents()[1].look, look(2));
    }

    /// Criterion 10: an agent added before the choice is made counts as the choice, in the same save.
    #[test]
    fn an_agent_added_before_the_choice_makes_it() {
        let folder = Folder::new("add-first");
        let mut roster = load(&folder);
        assert_eq!(
            add(&mut roster, "Solo", "Does it all", Runs::Codex),
            Changed::Saved
        );
        assert!(roster.chosen());
        let again = load(&folder);
        assert!(again.chosen());
        assert_eq!(names(&again), ["Solo"]);
        assert_eq!(again.agents()[0].look, look(1));
    }

    /// Criterion 15: Add an agent fills Reviewer, Fixer, Ops and Scout in turn, skipping a name an agent has in other
    /// case, then nothing; Reviewer again once it is removed. The tool is the one 5b would give that member now.
    #[test]
    fn the_next_member_is_the_first_team_name_not_used() {
        let folder = Folder::new("next");
        let mut roster = started(&folder, Start::One);
        let next = |roster: &Roster, offer| {
            let member = roster.next_member(offer);
            (member.name, member.role, member.tool, member.look)
        };
        assert_eq!(
            next(&roster, Offer::Table),
            (
                "Reviewer",
                "Reviews pull requests",
                Some(Runs::ClaudeCode),
                look(2)
            )
        );
        add(
            &mut roster,
            "Reviewer",
            "Reviews pull requests",
            Runs::ClaudeCode,
        );
        assert_eq!(
            next(&roster, Offer::Table),
            ("Fixer", "Fixes bugs", Some(Runs::Codex), look(3))
        );
        add(&mut roster, "fixer", "", Runs::Codex);
        assert_eq!(next(&roster, Offer::Table).0, "Ops");
        assert_eq!(
            next(&roster, Offer::Every(Runs::Codex)).2,
            Some(Runs::Codex)
        );
        add(&mut roster, "Ops", "", Runs::ClaudeCode);
        assert_eq!(next(&roster, Offer::Table).0, "Scout");
        add(&mut roster, "Scout", "", Runs::ClaudeCode);
        assert_eq!(
            next(&roster, Offer::Table),
            ("", "", Some(Runs::Codex), look(6))
        );
        assert_eq!(
            next(&roster, Offer::Every(Runs::ClaudeCode)).2,
            Some(Runs::ClaudeCode)
        );
        assert_eq!(next(&roster, Offer::Waiting).2, None);
        remove(&mut roster, "Reviewer");
        assert_eq!(next(&roster, Offer::Table).0, "Reviewer");
        assert_eq!(next(&roster, Offer::Table).3, look(2));
    }

    /// Criterion 17: when a rename, a tool change, a removal or a new agent can't be saved, nothing changes, also
    /// after a restart.
    #[test]
    fn a_change_that_cant_be_saved_changes_nothing() {
        let folder = Folder::new("change-fails");
        let mut roster = started(&folder, Start::Team);
        fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o555)).unwrap();
        assert_eq!(rename(&mut roster, "Fixer", "Mender"), Changed::NotSaved);
        assert_eq!(
            roster.set_tool("Fixer", Runs::ClaudeCode),
            Changed::NotSaved
        );
        assert_eq!(remove(&mut roster, "Fixer"), Changed::NotSaved);
        assert_eq!(
            add(&mut roster, "Critic", "", Runs::Codex),
            Changed::NotSaved
        );
        assert_eq!(named(&roster), team_table());
        fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(named(&load(&folder)), team_table());

        let mut unsaved = Roster::load(None, false);
        assert_eq!(
            add(&mut unsaved, "Critic", "", Runs::Codex),
            Changed::NotSaved
        );
        assert!(!unsaved.chosen());
        assert!(unsaved.agents().is_empty());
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
