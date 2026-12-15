/// The commands the page may send. Tauri makes an `allow-` and a `deny-` permission for each, and refuses a command
/// that no capability allows, so each one the app registers must be listed here and allowed in a capability.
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

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("could not run the Tauri build");
}
