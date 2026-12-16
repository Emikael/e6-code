//! The Coding tools rows as the page gets them: each tool's state and version, and never a program's location.

use serde::Serialize;

use super::Tool;
use super::look::{Finding, Row, State};
use super::start::SignedIn;

/// One row of Settings › Coding tools.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowView {
    pub tool: Tool,
    pub state: Shown,
    /// Claude Code's or Codex's version, when it answered one.
    pub version: Option<String>,
}

/// What a row shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Shown {
    Checking,
    Ready,
    SignedOut,
    /// Found, and whether it is signed in can't be told.
    Found,
    /// Found, and another account on this Mac can change it, so E6 Code won't run it.
    Changeable,
    CantRunYet,
    NotFound,
}

/// The five rows, in the order of `Tool::ALL`.
pub fn rows(rows: &[Row; 5]) -> Vec<RowView> {
    Tool::ALL
        .into_iter()
        .zip(rows)
        .map(|(tool, row)| {
            let (state, version) = shown(row);
            RowView {
                tool,
                state,
                version,
            }
        })
        .collect()
}

fn shown(row: &Row) -> (Shown, Option<String>) {
    let Row::Done(finding) = row else {
        return (Shown::Checking, None);
    };
    let Finding::Found { state, .. } = finding else {
        return (Shown::NotFound, None);
    };
    match state {
        State::CantRunYet => (Shown::CantRunYet, None),
        State::Changeable(_) => (Shown::Changeable, None),
        State::Asked(answer) => {
            let shown = match answer.signed_in {
                SignedIn::Yes => Shown::Ready,
                SignedIn::No => Shown::SignedOut,
                SignedIn::CantTell => Shown::Found,
            };
            (shown, answer.version.clone())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::rows;
    use crate::coding_tools::changeable::{Changeable, Why};
    use crate::coding_tools::look::{Finding, Row, State};
    use crate::coding_tools::start::{Answer, SignedIn};
    use std::path::PathBuf;

    fn asked(version: Option<&str>, signed_in: SignedIn) -> Row {
        Row::Done(Finding::Found {
            program: PathBuf::from("/Users/someone/secret place/bin/tool"),
            state: State::Asked(Answer {
                version: version.map(str::to_owned),
                signed_in,
            }),
        })
    }

    fn sent(shown: [Row; 5]) -> Vec<serde_json::Value> {
        let text = serde_json::to_string(&rows(&shown)).unwrap();
        assert!(!text.contains("secret place"), "{text}");
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn each_state_is_sent_with_the_tools_name_and_version_and_no_location() {
        let changeable = Row::Done(Finding::Found {
            program: PathBuf::from("/Users/someone/secret place/bin/grok"),
            state: State::Changeable(Changeable {
                path: PathBuf::from("/Users/someone/secret place/bin"),
                why: Why::Everyone,
            }),
        });
        let cant_run_yet = Row::Done(Finding::Found {
            program: PathBuf::from("/Users/someone/secret place/bin/agy"),
            state: State::CantRunYet,
        });
        assert_eq!(
            serde_json::Value::from(sent([
                asked(Some("2.1.89"), SignedIn::Yes),
                asked(None, SignedIn::No),
                cant_run_yet,
                changeable,
                Row::Done(Finding::NotFound),
            ])),
            serde_json::json!([
                {"tool": "claudeCode", "state": "ready", "version": "2.1.89"},
                {"tool": "codex", "state": "signedOut", "version": null},
                {"tool": "gemini", "state": "cantRunYet", "version": null},
                {"tool": "grok", "state": "changeable", "version": null},
                {"tool": "openCode", "state": "notFound", "version": null},
            ])
        );
        assert_eq!(
            sent([
                asked(Some("0.98.0"), SignedIn::CantTell),
                Row::Checking,
                Row::Checking,
                Row::Checking,
                Row::Checking,
            ])[0..2],
            [
                serde_json::json!({"tool": "claudeCode", "state": "found", "version": "0.98.0"}),
                serde_json::json!({"tool": "codex", "state": "checking", "version": null}),
            ]
        );
    }
}
