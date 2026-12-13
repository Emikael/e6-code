//! Which coding tools are on this Mac (BD-009): where each tool's program is, whether another user can change it, and
//! what Claude Code and Codex answer when asked their version and whether they are signed in.

pub mod account;
pub mod changeable;
pub mod finder;
pub mod folders;
pub mod login_shell;
pub mod mac;
pub mod start;
#[cfg(test)]
mod testing;

/// The five coding tools, in the order Settings shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    ClaudeCode,
    Codex,
    Gemini,
    Grok,
    OpenCode,
}

impl Tool {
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

    /// Whether E6 Code starts this tool in this phase: only Claude Code and Codex.
    pub fn runs_in_this_phase(self) -> bool {
        matches!(self, Tool::ClaudeCode | Tool::Codex)
    }
}
