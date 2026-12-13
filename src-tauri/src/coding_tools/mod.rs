//! Which coding tools are on this Mac (BD-009): where each tool's program is, whether another user can change it, and
//! what Claude Code and Codex answer when asked their version and whether they are signed in.

pub mod changeable;
pub mod mac;
pub mod folders;
#[cfg(test)]
mod testing;
