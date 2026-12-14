//! Which coding tools are on this Mac (BD-009): where each tool's program is, whether another user can change it, and
//! what Claude Code and Codex answer when asked their version and whether they are signed in.

pub mod account;
pub mod actions;
pub mod alone;
pub mod app;
pub mod changeable;
pub mod finder;
pub mod folders;
pub mod login_shell;
pub mod look;
pub mod mac;
pub mod real_mac;
pub mod service;
pub mod start;
#[cfg(test)]
pub(crate) mod testing;
pub mod view;

/// The five coding tools, in the order Settings shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tool {
    ClaudeCode,
    Codex,
    Gemini,
    Grok,
    OpenCode,
}

impl Tool {
    /// The tool's place in `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }

    pub const ALL: [Tool; 5] = [
        Tool::ClaudeCode,
        Tool::Codex,
        Tool::Gemini,
        Tool::Grok,
        Tool::OpenCode,
    ];

    /// The names of the tool's programs, as its install pages give them (decision 0011). Gemini is found by the
    /// Antigravity CLI or by the Gemini CLI.
    pub fn programs(self) -> &'static [&'static str] {
        match self {
            Tool::ClaudeCode => &["claude"],
            Tool::Codex => &["codex"],
            Tool::Gemini => &["agy", "gemini"],
            Tool::Grok => &["grok"],
            Tool::OpenCode => &["opencode"],
        }
    }

    /// The tool as one that E6 Code starts, when it does in this phase: only Claude Code and Codex.
    pub fn runs(self) -> Option<Runs> {
        match self {
            Tool::ClaudeCode => Some(Runs::ClaudeCode),
            Tool::Codex => Some(Runs::Codex),
            Tool::Gemini | Tool::Grok | Tool::OpenCode => None,
        }
    }
}

/// The tools that E6 Code starts in this phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Runs {
    ClaudeCode,
    Codex,
}
