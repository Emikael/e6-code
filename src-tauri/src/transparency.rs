//! Reduce Transparency (BD-002, "What the app guarantees"): while the macOS setting is on, there are no glows and every
//! glass value is a solid surface colour. The shared set does that under `:root[data-transparency="reduced"]`; the core
//! reads the setting and marks the page, at start and each time the setting changes while the app runs.

/// The script that marks the page for the setting: `data-transparency="reduced"` on the page's root while it is on,
/// and no mark while it is off.
pub fn transparency_script(reduced: bool) -> &'static str {
    if reduced {
        r#"document.documentElement.dataset.transparency = "reduced";"#
    } else {
        "delete document.documentElement.dataset.transparency;"
    }
}

/// Whether Reduce Transparency is on in macOS's Accessibility settings now.
#[cfg(target_os = "macos")]
pub fn reduced_now() -> bool {
    objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency()
}

#[cfg(not(target_os = "macos"))]
pub fn reduced_now() -> bool {
    false
}

/// Calls `on_change` with the setting's new value each time macOS changes its display settings for accessibility,
/// until the app quits.
#[cfg(target_os = "macos")]
pub fn follow_changes(on_change: impl Fn(bool) + Send + 'static) {
    use std::ptr::NonNull;

    use block2::RcBlock;
    use objc2_app_kit::{NSWorkspace, NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification};
    use objc2_foundation::NSNotification;

    let changed = RcBlock::new(move |_: NonNull<NSNotification>| on_change(reduced_now()));
    // SAFETY: the name is AppKit's own constant, which is set for the whole run. No object and no queue are given, so
    // the block runs on the thread that posts the change, and it may: it captures only what is `Send`.
    let observer = unsafe {
        NSWorkspace::sharedWorkspace()
            .notificationCenter()
            .addObserverForName_object_queue_usingBlock(
                Some(NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification),
                None,
                None,
                &changed,
            )
    };
    // The app follows the setting for as long as it runs, so the observer is never removed, and the token that could
    // remove it is kept for the whole run rather than released.
    std::mem::forget(observer);
}

#[cfg(not(target_os = "macos"))]
pub fn follow_changes(_on_change: impl Fn(bool) + Send + 'static) {}
