//! The native alerts of removing a repository (BD-006, design §4): the confirmation, and the message that it
//! couldn't be removed. Built from Apple's documented `NSAlert`; they run as modal alerts on the main thread.

use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAlert, NSAlertFirstButtonReturn, NSAlertStyle, NSButtonCell, NSEvent, NSEventMask,
    NSEventModifierFlags,
};
use objc2_foundation::{MainThreadMarker, NSString};

/// The confirmation's title: "Remove factory-app from E6 Code?"
pub fn removal_title(name: &str) -> String {
    format!("Remove {name} from E6 Code?")
}

/// The confirmation's text.
pub const REMOVAL_TEXT: &str = "The folder stays on your Mac, with its files and git history. \
     You can add it again at any time.";

/// The message after a failed save: "factory-app couldn't be removed. Try again."
pub fn not_removed_title(name: &str) -> String {
    format!("{name} couldn't be removed. Try again.")
}

/// The confirmation, laid out but not shown: Cancel, the window's default button, which Return presses, then Remove.
///
/// AppKit gives a button titled Cancel the Esc key, and then Return to no button, even when Cancel comes first; making
/// it the default button gives it Return in place of Esc (decision 0006). `confirm_removal` gives Esc to it.
pub fn removal(main_thread: MainThreadMarker, name: &str) -> Retained<NSAlert> {
    let alert = NSAlert::new(main_thread);
    alert.setAlertStyle(NSAlertStyle::Warning);
    alert.setMessageText(&NSString::from_str(&removal_title(name)));
    alert.setInformativeText(&NSString::from_str(REMOVAL_TEXT));
    let cancel = alert.addButtonWithTitle(&NSString::from_str("Cancel"));
    let remove = alert.addButtonWithTitle(&NSString::from_str("Remove"));
    remove.setHasDestructiveAction(true);
    alert.layout();
    if let Some(cell) = cancel
        .cell()
        .and_then(|cell| cell.downcast::<NSButtonCell>().ok())
    {
        alert.window().setDefaultButtonCell(Some(&cell));
    }
    alert
}

/// Shows the confirmation as a modal alert and waits for the answer: true for Remove. While it shows, a plain Esc in
/// the alert presses Cancel.
pub fn confirm_removal(main_thread: MainThreadMarker, name: &str) -> bool {
    let alert = removal(main_thread, name);
    let window = alert.window();
    let cancel = alert.buttons().firstObject();
    let esc = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        // SAFETY: AppKit passes the event it is about to send, which lives for the call.
        let event = unsafe { event.as_ref() };
        let in_alert = event
            .window(main_thread)
            .is_some_and(|shown| Retained::as_ptr(&shown) == Retained::as_ptr(&window));
        if in_alert && presses_cancel(event.keyCode(), event.modifierFlags()) {
            if let Some(cancel) = &cancel {
                // SAFETY: no sender is passed, which a button's click allows.
                unsafe { cancel.performClick(None) };
            }
            return std::ptr::null_mut();
        }
        std::ptr::from_ref(event).cast_mut()
    });
    // SAFETY: the handler returns the event it was given, or null.
    let monitor = unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &esc)
    };
    let response = alert.runModal();
    if let Some(monitor) = monitor {
        // SAFETY: `monitor` is what `addLocalMonitorForEventsMatchingMask_handler` gave.
        unsafe { NSEvent::removeMonitor(&monitor) };
    }
    removal_confirmed(response)
}

/// Shows the message that `name` couldn't be removed, and waits for OK.
pub fn tell_not_removed(main_thread: MainThreadMarker, name: &str) {
    not_removed(main_thread, name).runModal();
}

/// The Esc key's code on Mac keyboards.
const ESC_KEY_CODE: u16 = 53;

/// Whether a key press in the confirmation presses Cancel: Esc with no modifier held.
pub fn presses_cancel(key_code: u16, modifiers: NSEventModifierFlags) -> bool {
    key_code == ESC_KEY_CODE
        && (modifiers & NSEventModifierFlags::DeviceIndependentFlagsMask).is_empty()
}

/// Whether the answer to `removal` was Remove.
pub fn removal_confirmed(response: isize) -> bool {
    response == NSAlertFirstButtonReturn + 1
}

/// The message that the repository couldn't be removed, with OK.
pub fn not_removed(main_thread: MainThreadMarker, name: &str) -> Retained<NSAlert> {
    let alert = NSAlert::new(main_thread);
    alert.setAlertStyle(NSAlertStyle::Warning);
    alert.setMessageText(&NSString::from_str(&not_removed_title(name)));
    alert.addButtonWithTitle(&NSString::from_str("OK"));
    alert
}
