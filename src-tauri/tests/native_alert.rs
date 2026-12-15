//! BD-006 criterion 1's confirmation, as AppKit builds it (design §4): the native alert names the repository, says the
//! folder stays, and has Cancel and Remove, with Cancel the default for Return. AppKit makes alerts on the main
//! thread only, so this file has its own `main` instead of the test harness. Running an alert needs a desktop session,
//! which the tests may not have, so which keys press Cancel is checked here, and pressing them in a running alert is
//! QA's to try (decision 0006).

fn main() {
    #[cfg(target_os = "macos")]
    macos::run();
}

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::Cell;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::rc::Rc;

    use e6_code::agents::app::REMOVAL_TEXT as AGENT_REMOVAL_TEXT;
    use e6_code::alert::{self, REMOVAL_TEXT};
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::sel;
    use objc2_app_kit::{
        NSAlert, NSAlertFirstButtonReturn, NSApplication, NSEvent, NSEventModifierFlags,
        NSEventType,
    };
    use objc2_foundation::{MainThreadMarker, NSMutableArray, NSPoint, NSString};

    type Check = (&'static str, fn(MainThreadMarker));

    fn titles(alert: &NSAlert) -> Vec<String> {
        alert
            .buttons()
            .iter()
            .map(|button| button.title().to_string())
            .collect()
    }

    fn keys(alert: &NSAlert) -> Vec<String> {
        alert
            .buttons()
            .iter()
            .map(|button| button.keyEquivalent().to_string())
            .collect()
    }

    fn the_confirmation_names_the_repository_and_says_the_folder_stays(
        main_thread: MainThreadMarker,
    ) {
        let alert = alert::removal(main_thread, "factory-app");
        assert_eq!(
            alert.messageText().to_string(),
            "Remove factory-app from E6 Code?"
        );
        assert_eq!(alert.informativeText().to_string(), REMOVAL_TEXT);
        assert_eq!(titles(&alert), ["Cancel", "Remove"]);
        assert!(
            alert::removal_confirmed(NSAlertFirstButtonReturn + 1),
            "the second button removes"
        );
        assert!(
            !alert::removal_confirmed(NSAlertFirstButtonReturn),
            "the first button cancels"
        );
    }

    fn return_is_cancels_key_and_remove_has_none(main_thread: MainThreadMarker) {
        let alert = alert::removal(main_thread, "factory-app");
        assert_eq!(keys(&alert), ["\r", ""]);
    }

    fn return_presses_cancel_as_the_windows_default_button(main_thread: MainThreadMarker) {
        let alert = alert::removal(main_thread, "factory-app");
        let default = alert
            .window()
            .defaultButtonCell()
            .expect("Return presses no button");
        let cancel = alert.buttons().firstObject().unwrap().cell().unwrap();
        assert!(std::ptr::eq(
            &**default as *const _ as *const u8,
            &*cancel as *const _ as *const u8
        ));
    }

    const ESC: u16 = 53;
    const RETURN: u16 = 36;

    /// Held keys that are not modifiers: Caps Lock, fn, and both, as AppKit reports them with Esc.
    fn not_modifiers() -> [NSEventModifierFlags; 3] {
        [
            NSEventModifierFlags::CapsLock,
            NSEventModifierFlags::Function,
            NSEventModifierFlags::CapsLock | NSEventModifierFlags::Function,
        ]
    }

    /// The modifiers that make Esc another shortcut.
    fn modifiers() -> [NSEventModifierFlags; 4] {
        [
            NSEventModifierFlags::Command,
            NSEventModifierFlags::Shift,
            NSEventModifierFlags::Option,
            NSEventModifierFlags::Control,
        ]
    }

    fn esc_with_no_modifier_presses_cancel_and_nothing_else_does(_: MainThreadMarker) {
        let none = NSEventModifierFlags::empty();
        assert!(alert::presses_cancel(ESC, none));
        assert!(
            alert::presses_cancel(ESC, NSEventModifierFlags::from_bits_retain(0x100)),
            "bits that name the keyboard's own keys don't count as a modifier"
        );
        for held in not_modifiers() {
            assert!(alert::presses_cancel(ESC, held), "Esc with {held:?}");
        }
        for held in modifiers() {
            assert!(!alert::presses_cancel(ESC, held), "Esc with {held:?}");
        }
        assert!(!alert::presses_cancel(RETURN, none));
    }

    /// A key press as AppKit sends it, in the window numbered `window`.
    fn key(code: u16, held: NSEventModifierFlags, window: isize) -> Retained<NSEvent> {
        let text = NSString::from_str(if code == ESC { "\u{1b}" } else { "\r" });
        NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
            NSEventType::KeyDown,
            NSPoint::new(0.0, 0.0),
            held,
            0.0,
            window,
            None,
            &text,
            &text,
            false,
            code,
        )
        .expect("AppKit made no key press")
    }

    fn the_alerts_esc_watch_presses_cancel_as_presses_cancel_says(main_thread: MainThreadMarker) {
        let app = NSApplication::sharedApplication(main_thread);
        let confirmation = alert::removal(main_thread, "factory-app");
        let window = confirmation.window();
        let number = window.windowNumber();
        let pressed = Rc::new(Cell::new(0));
        let count = Rc::clone(&pressed);
        let watch = alert::watch_esc(window, move || count.set(count.get() + 1))
            .expect("AppKit took no key watch");
        let presses = |code: u16, held: NSEventModifierFlags, window: isize| {
            let before = pressed.get();
            app.sendEvent(&key(code, held, window));
            pressed.get() > before
        };
        let none = NSEventModifierFlags::empty();
        assert!(presses(ESC, none, number), "Esc");
        for held in not_modifiers() {
            assert!(presses(ESC, held, number), "Esc with {held:?}");
        }
        for held in modifiers() {
            assert!(!presses(ESC, held, number), "Esc with {held:?}");
        }
        assert!(!presses(RETURN, none, number), "Return");
        assert!(!presses(ESC, none, number + 4242), "Esc in another window");
        drop(watch);
        assert!(!presses(ESC, none, number), "Esc once the alert is gone");
    }

    /// `confirm_removal` runs the confirmation with its Esc watch on: a plain Esc in it presses Cancel. The Cancel
    /// button is pointed at a list here, which each press adds the button to, since the alert doesn't run.
    fn the_confirmation_runs_with_its_esc_watch_on(main_thread: MainThreadMarker) {
        let app = NSApplication::sharedApplication(main_thread);
        let pressed = NSMutableArray::<AnyObject>::new();
        alert::confirm_removal_with(main_thread, "factory-app", |confirmation| {
            let cancel = confirmation.buttons().firstObject().expect("no Cancel");
            // SAFETY: the list outlives the run, and `addObject:` takes the button that sends it.
            unsafe {
                cancel.setTarget(Some(&pressed));
                cancel.setAction(Some(sel!(addObject:)));
            }
            let number = confirmation.window().windowNumber();
            app.sendEvent(&key(ESC, NSEventModifierFlags::empty(), number));
            NSAlertFirstButtonReturn
        });
        assert_eq!(pressed.count(), 1, "Esc pressed Cancel");
    }

    fn the_failure_message_names_the_repository_and_has_ok(main_thread: MainThreadMarker) {
        let alert = alert::not_removed(main_thread, "factory-app");
        assert_eq!(
            alert.messageText().to_string(),
            "factory-app couldn't be removed. Try again."
        );
        assert_eq!(titles(&alert), ["OK"]);
        assert_eq!(keys(&alert), ["\r"]);
    }

    /// BD-010: a failed **Start** shows its message with OK alone, and Return presses OK, not 5b's **Start**.
    fn the_agents_message_has_ok_alone_on_return(main_thread: MainThreadMarker) {
        let alert = alert::agents_not_created(main_thread);
        assert_eq!(
            alert.messageText().to_string(),
            "The agents couldn't be created. Try again."
        );
        assert_eq!(titles(&alert), ["OK"]);
        assert_eq!(keys(&alert), ["\r"]);
    }

    /// BD-010 criterion 14: "Remove Fixer?" with its text, Cancel then Remove, and Cancel the default for Return.
    fn the_agents_question_names_it_with_cancel_the_default(main_thread: MainThreadMarker) {
        let alert = alert::agent_removal(main_thread, "Fixer");
        assert_eq!(alert.messageText().to_string(), "Remove Fixer?");
        assert_eq!(alert.informativeText().to_string(), AGENT_REMOVAL_TEXT);
        assert_eq!(
            AGENT_REMOVAL_TEXT,
            "Its tasks stay, with its name and look. It can't be given new work."
        );
        assert_eq!(titles(&alert), ["Cancel", "Remove"]);
        assert_eq!(keys(&alert), ["\r", ""]);
        let default = alert
            .window()
            .defaultButtonCell()
            .expect("Return presses no button");
        let cancel = alert.buttons().firstObject().unwrap().cell().unwrap();
        assert!(std::ptr::eq(
            &**default as *const _ as *const u8,
            &*cancel as *const _ as *const u8
        ));
    }

    /// BD-010 criterion 14: Esc in the agent's question presses Cancel, as in a repository's.
    fn the_agents_question_runs_with_its_esc_watch_on(main_thread: MainThreadMarker) {
        let app = NSApplication::sharedApplication(main_thread);
        let pressed = NSMutableArray::<AnyObject>::new();
        let removed = alert::confirm_agent_removal_with(main_thread, "Fixer", |question| {
            assert_eq!(question.messageText().to_string(), "Remove Fixer?");
            let cancel = question.buttons().firstObject().expect("no Cancel");
            // SAFETY: the list outlives the run, and `addObject:` takes the button that sends it.
            unsafe {
                cancel.setTarget(Some(&pressed));
                cancel.setAction(Some(sel!(addObject:)));
            }
            let number = question.window().windowNumber();
            app.sendEvent(&key(ESC, NSEventModifierFlags::empty(), number));
            NSAlertFirstButtonReturn
        });
        assert_eq!(pressed.count(), 1, "Esc pressed Cancel");
        assert!(!removed);
    }

    /// BD-010 criterion 17: a change that can't be saved says so, with OK alone on Return.
    fn the_change_message_has_ok_alone_on_return(main_thread: MainThreadMarker) {
        let alert = alert::change_not_saved(main_thread);
        assert_eq!(
            alert.messageText().to_string(),
            "The change couldn't be saved. Try again."
        );
        assert_eq!(titles(&alert), ["OK"]);
        assert_eq!(keys(&alert), ["\r"]);
    }

    pub fn run() {
        let main_thread = MainThreadMarker::new().expect("the checks don't run on the main thread");
        let checks: [Check; 11] = [
            (
                "the_confirmation_names_the_repository_and_says_the_folder_stays",
                the_confirmation_names_the_repository_and_says_the_folder_stays,
            ),
            (
                "return_is_cancels_key_and_remove_has_none",
                return_is_cancels_key_and_remove_has_none,
            ),
            (
                "return_presses_cancel_as_the_windows_default_button",
                return_presses_cancel_as_the_windows_default_button,
            ),
            (
                "esc_with_no_modifier_presses_cancel_and_nothing_else_does",
                esc_with_no_modifier_presses_cancel_and_nothing_else_does,
            ),
            (
                "the_alerts_esc_watch_presses_cancel_as_presses_cancel_says",
                the_alerts_esc_watch_presses_cancel_as_presses_cancel_says,
            ),
            (
                "the_confirmation_runs_with_its_esc_watch_on",
                the_confirmation_runs_with_its_esc_watch_on,
            ),
            (
                "the_failure_message_names_the_repository_and_has_ok",
                the_failure_message_names_the_repository_and_has_ok,
            ),
            (
                "the_agents_message_has_ok_alone_on_return",
                the_agents_message_has_ok_alone_on_return,
            ),
            (
                "the_agents_question_names_it_with_cancel_the_default",
                the_agents_question_names_it_with_cancel_the_default,
            ),
            (
                "the_agents_question_runs_with_its_esc_watch_on",
                the_agents_question_runs_with_its_esc_watch_on,
            ),
            (
                "the_change_message_has_ok_alone_on_return",
                the_change_message_has_ok_alone_on_return,
            ),
        ];
        let mut failed = 0;
        for (name, check) in checks {
            let passed = catch_unwind(AssertUnwindSafe(|| check(main_thread))).is_ok();
            println!("test {name} ... {}", if passed { "ok" } else { "FAILED" });
            failed += usize::from(!passed);
        }
        let outcome = if failed == 0 { "ok" } else { "FAILED" };
        println!(
            "\ntest result: {outcome}. {} passed; {failed} failed",
            checks.len() - failed
        );
        if failed > 0 {
            std::process::exit(101);
        }
    }
}
