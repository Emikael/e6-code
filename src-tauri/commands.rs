/// The commands the page may send. Tauri makes an `allow-` and a `deny-` permission for each, and refuses a command
/// that no capability allows, so each one the app registers must be listed here and allowed in a capability.
/// `build.rs`, the permissions test in `src/lib.rs` and `tests/config.rs` all read this list.
const COMMANDS: &[&str] = &[
    "title_bar_double_click",
    "repositories",
    "add_repository",
    "choose_another_folder",
    "add_dropped",
    "accept_offer",
    "leave_offer",
    "open_added",
    "open_repository",
    "repository_menu",
    "choose_theme",
    "shortcuts",
    "coding_tools",
    "check_tools_again",
    "get_tool",
    "sign_in_tool",
    "agents",
    "start_agents",
    "rename_agent",
    "set_agent_tool",
    "add_agent",
    "remove_agent",
];
