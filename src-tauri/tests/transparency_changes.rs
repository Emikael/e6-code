//! BD-002, "Reduce Transparency": the app follows the setting while it runs. The test posts macOS's notice that the
//! accessibility display settings changed, in its own process only, and checks that the shell's follower hears it.
//! Nothing changes the Mac's settings. The follower's observer stays until the process ends, so this file has one test.

#![cfg(target_os = "macos")]

use std::sync::{Arc, Mutex, PoisonError};

use e6_code::shell::Shell;
use e6_code::transparency;
use objc2_app_kit::{NSWorkspace, NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification};

#[test]
fn the_shell_hears_each_change_macos_posts() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let record = Arc::clone(&heard);
    let shell = Shell::of_this_build(
        None,
        transparency::reduced_now,
        transparency::follow_changes,
    );
    (shell.follow_transparency)(Box::new(move |reduced| {
        record
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(reduced);
    }));

    let workspace = NSWorkspace::sharedWorkspace();
    // SAFETY: the name is AppKit's own constant, set for the whole run, and the notice carries no object.
    unsafe {
        workspace.notificationCenter().postNotificationName_object(
            NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification,
            None,
        );
    }

    assert_eq!(
        *heard.lock().unwrap(),
        [workspace.accessibilityDisplayShouldReduceTransparency()],
        "the app doesn't hear macOS's changes of Reduce Transparency"
    );
}
