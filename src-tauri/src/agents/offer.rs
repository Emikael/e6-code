//! Which coding tool new agents get (BD-010, "Which tool each agent gets"), from the last answer BD-009's checks gave
//! for Claude Code and Codex. Gemini, Grok and OpenCode can never be given.

use serde::Serialize;

use crate::coding_tools::Runs;
use crate::coding_tools::view::Shown;

/// What new agents get, as the page and **Start** both read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "tool")]
pub enum Offer {
    /// Claude Code or Codex has had no answer yet: nothing can be started.
    Waiting,
    /// Neither tool can be given: no agent can be created.
    Nothing,
    /// The tools of the team table; one agent gets Codex.
    Table,
    /// Every new agent gets this tool.
    Every(Runs),
}

impl Offer {
    /// The offer for the last answers about Claude Code and Codex; `None` is a tool with no answer yet.
    pub fn from_answers(claude_code: Option<Shown>, codex: Option<Shown>) -> Offer {
        let (Some(claude_code), Some(codex)) = (answered(claude_code), answered(codex)) else {
            return Offer::Waiting;
        };
        match (can_be_given(claude_code), can_be_given(codex)) {
            (false, false) => Offer::Nothing,
            (true, false) => Offer::Every(Runs::ClaudeCode),
            (false, true) => Offer::Every(Runs::Codex),
            (true, true) => match (claude_code == Shown::SignedOut, codex == Shown::SignedOut) {
                (true, false) => Offer::Every(Runs::Codex),
                (false, true) => Offer::Every(Runs::ClaudeCode),
                _ => Offer::Table,
            },
        }
    }

    /// The tool that a new agent gets whose place in the team table has `table_tool`.
    pub fn tool_for(self, table_tool: Runs) -> Option<Runs> {
        match self {
            Offer::Waiting | Offer::Nothing => None,
            Offer::Table => Some(table_tool),
            Offer::Every(tool) => Some(tool),
        }
    }

    /// Whether agents can be created now.
    pub fn can_create(self) -> bool {
        matches!(self, Offer::Table | Offer::Every(_))
    }
}

fn answered(shown: Option<Shown>) -> Option<Shown> {
    shown.filter(|&shown| shown != Shown::Checking)
}

/// Found and runnable by E6 Code, also when signed out or when its sign-in can't be told.
pub fn can_be_given(shown: Shown) -> bool {
    matches!(shown, Shown::Ready | Shown::SignedOut | Shown::Found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Shown::*;

    const GIVEN: [Shown; 3] = [Ready, SignedOut, Found];
    const NOT_GIVEN: [Shown; 4] = [NotFound, Changeable, CantRunYet, Checking];

    #[test]
    fn with_only_one_tool_to_give_every_agent_gets_it() {
        for given in GIVEN {
            for not_given in [NotFound, Changeable] {
                assert_eq!(
                    Offer::from_answers(Some(given), Some(not_given)),
                    Offer::Every(Runs::ClaudeCode)
                );
                assert_eq!(
                    Offer::from_answers(Some(not_given), Some(given)),
                    Offer::Every(Runs::Codex)
                );
            }
        }
    }

    #[test]
    fn with_neither_tool_to_give_no_agent_can_be_created() {
        for claude_code in [NotFound, Changeable] {
            for codex in [NotFound, Changeable] {
                assert_eq!(
                    Offer::from_answers(Some(claude_code), Some(codex)),
                    Offer::Nothing
                );
            }
        }
    }

    #[test]
    fn with_both_to_give_and_one_signed_out_every_agent_gets_the_other() {
        for other in [Ready, Found] {
            assert_eq!(
                Offer::from_answers(Some(SignedOut), Some(other)),
                Offer::Every(Runs::Codex)
            );
            assert_eq!(
                Offer::from_answers(Some(other), Some(SignedOut)),
                Offer::Every(Runs::ClaudeCode)
            );
        }
    }

    #[test]
    fn with_both_or_neither_signed_out_the_team_table_holds() {
        for (claude_code, codex) in [
            (SignedOut, SignedOut),
            (Ready, Ready),
            (Ready, Found),
            (Found, Found),
            (Found, Ready),
        ] {
            assert_eq!(
                Offer::from_answers(Some(claude_code), Some(codex)),
                Offer::Table
            );
        }
    }

    #[test]
    fn before_both_have_a_first_answer_nothing_can_start() {
        for answer in GIVEN.into_iter().chain(NOT_GIVEN) {
            assert_eq!(Offer::from_answers(None, Some(answer)), Offer::Waiting);
            assert_eq!(Offer::from_answers(Some(answer), None), Offer::Waiting);
        }
        assert_eq!(Offer::from_answers(None, None), Offer::Waiting);
    }

    #[test]
    fn each_place_in_the_table_gets_the_offered_tool() {
        for table_tool in [Runs::ClaudeCode, Runs::Codex] {
            assert_eq!(Offer::Table.tool_for(table_tool), Some(table_tool));
            assert_eq!(
                Offer::Every(Runs::Codex).tool_for(table_tool),
                Some(Runs::Codex)
            );
            assert_eq!(
                Offer::Every(Runs::ClaudeCode).tool_for(table_tool),
                Some(Runs::ClaudeCode)
            );
            assert_eq!(Offer::Nothing.tool_for(table_tool), None);
            assert_eq!(Offer::Waiting.tool_for(table_tool), None);
        }
    }
}
