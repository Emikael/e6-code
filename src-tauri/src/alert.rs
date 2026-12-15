//! The native alerts of removing a repository (BD-006, design §4): the confirmation, and the message that it
//! couldn't be removed; and the agents' (BD-010): removing one, and the messages that a start or a change failed. Built from Apple's documented `NSAlert`; they run as modal alerts on the main thread.

use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSAlert, NSAlertFirstButtonReturn, NSAlertStyle, NSButtonCell, NSEvent, NSEventMask,
    NSEventModifierFlags, NSWindow,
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
    question(main_thread, &removal_title(name), REMOVAL_TEXT)
}

/// A removal question with `title` and `text`, laid out as `removal` says.
fn question(main_thread: MainThreadMarker, title: &str, text: &str) -> Retained<NSAlert> {
    let alert = NSAlert::new(main_thread);
    alert.setAlertStyle(NSAlertStyle::Warning);
    alert.setMessageText(&NSString::from_str(title));
    alert.setInformativeText(&NSString::from_str(text));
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
    confirm_removal_with(main_thread, name, |alert| alert.runModal())
}

/// As `confirm_removal`, with the confirmation run by `run`, which gives AppKit's answer.
pub fn confirm_removal_with(
    main_thread: MainThreadMarker,
    name: &str,
    run: impl FnOnce(&NSAlert) -> isize,
) -> bool {
    ask(&removal(main_thread, name), run)
}

/// Runs the removal question `alert` with `run`, with a plain Esc in it pressing Cancel: true for Remove.
fn ask(alert: &NSAlert, run: impl FnOnce(&NSAlert) -> isize) -> bool {
    let cancel = alert.buttons().firstObject();
    let watch = watch_esc(alert.window(), move || {
        if let Some(cancel) = &cancel {
            // SAFETY: no sender is passed, which a button's click allows.
            unsafe { cancel.performClick(None) };
        }
    });
    let response = run(alert);
    drop(watch);
    removal_confirmed(response)
}

/// Watches the app's key presses until dropped: an Esc that `presses_cancel` takes, in `window`, calls `press` and goes
/// no further. The window is compared when the key is pressed, since a window has its number only once it shows.
pub fn watch_esc(window: Retained<NSWindow>, press: impl Fn() + 'static) -> Option<EscWatch> {
    let esc = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        // SAFETY: AppKit passes the event it is about to send, which lives for the call.
        let event = unsafe { event.as_ref() };
        if event.windowNumber() == window.windowNumber()
            && presses_cancel(event.keyCode(), event.modifierFlags())
        {
            press();
            return std::ptr::null_mut();
        }
        std::ptr::from_ref(event).cast_mut()
    });
    // SAFETY: the handler returns the event it was given, or null.
    unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &esc) }
        .map(EscWatch)
}

/// The watch of `watch_esc`, which ends when dropped.
pub struct EscWatch(Retained<AnyObject>);

impl Drop for EscWatch {
    fn drop(&mut self) {
        // SAFETY: the monitor is what `addLocalMonitorForEventsMatchingMask_handler` gave, and is removed once.
        unsafe { NSEvent::removeMonitor(&self.0) };
    }
}

/// Shows the message that `name` couldn't be removed, and waits for OK.
pub fn tell_not_removed(main_thread: MainThreadMarker, name: &str) {
    not_removed(main_thread, name).runModal();
}

/// Shows the message that the agents couldn't be created (BD-010), and waits for OK.
pub fn tell_agents_not_created(main_thread: MainThreadMarker) {
    agents_not_created(main_thread).runModal();
}

/// The message that the agents couldn't be created, with OK.
pub fn agents_not_created(main_thread: MainThreadMarker) -> Retained<NSAlert> {
    message(main_thread, crate::agents::app::NOT_CREATED)
}

/// The question of removing an agent (BD-010), laid out but not shown, as `removal` lays out a repository's.
pub fn agent_removal(main_thread: MainThreadMarker, name: &str) -> Retained<NSAlert> {
    use crate::agents::app::{REMOVAL_TEXT, removal_title};
    question(main_thread, &removal_title(name), REMOVAL_TEXT)
}

/// Shows the question of removing the agent `name` and waits for the answer: true for Remove.
pub fn confirm_agent_removal(main_thread: MainThreadMarker, name: &str) -> bool {
    confirm_agent_removal_with(main_thread, name, |alert| alert.runModal())
}

/// As `confirm_agent_removal`, with the question run by `run`, which gives AppKit's answer.
pub fn confirm_agent_removal_with(
    main_thread: MainThreadMarker,
    name: &str,
    run: impl FnOnce(&NSAlert) -> isize,
) -> bool {
    ask(&agent_removal(main_thread, name), run)
}

/// Shows the message that a change in Settings › Agents couldn't be saved, and waits for OK.
pub fn tell_change_not_saved(main_thread: MainThreadMarker) {
    change_not_saved(main_thread).runModal();
}

/// The message that a change in Settings › Agents couldn't be saved, with OK.
pub fn change_not_saved(main_thread: MainThreadMarker) -> Retained<NSAlert> {
    message(main_thread, crate::agents::app::NOT_SAVED)
}

/// A message with `title` and OK.
fn message(main_thread: MainThreadMarker, title: &str) -> Retained<NSAlert> {
    let alert = NSAlert::new(main_thread);
    alert.setAlertStyle(NSAlertStyle::Warning);
    alert.setMessageText(&NSString::from_str(title));
    alert.addButtonWithTitle(&NSString::from_str("OK"));
    alert
}

/// The Esc key's code on Mac keyboards.
const ESC_KEY_CODE: u16 = 53;

/// Whether a key press in the confirmation presses Cancel: Esc with none of Command, Shift, Option and Control held.
/// Caps Lock and fn don't count, and nor do the bits that name the keyboard's own keys.
pub fn presses_cancel(key_code: u16, modifiers: NSEventModifierFlags) -> bool {
    key_code == ESC_KEY_CODE
        && !modifiers.intersects(
            NSEventModifierFlags::Command
                | NSEventModifierFlags::Shift
                | NSEventModifierFlags::Option
                | NSEventModifierFlags::Control,
        )
}

/// Whether the answer to `removal` was Remove.
pub fn removal_confirmed(response: isize) -> bool {
    response == NSAlertFirstButtonReturn + 1
}

/// The message that the repository couldn't be removed, with OK.
pub fn not_removed(main_thread: MainThreadMarker, name: &str) -> Retained<NSAlert> {
    message(main_thread, &not_removed_title(name))
}
