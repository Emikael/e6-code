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
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use e6_code::alert::{self, REMOVAL_TEXT};
    use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSEventModifierFlags};
    use objc2_foundation::MainThreadMarker;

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

    fn esc_with_no_modifier_presses_cancel_and_nothing_else_does(_: MainThreadMarker) {
        const ESC: u16 = 53;
        const RETURN: u16 = 36;
        let none = NSEventModifierFlags::empty();
        assert!(alert::presses_cancel(ESC, none));
        assert!(
            alert::presses_cancel(ESC, NSEventModifierFlags::from_bits_retain(0x100)),
            "bits that name the keyboard's own keys don't count as a modifier"
        );
        for held in [
            NSEventModifierFlags::Command,
            NSEventModifierFlags::Shift,
            NSEventModifierFlags::Option,
            NSEventModifierFlags::Control,
        ] {
            assert!(!alert::presses_cancel(ESC, held), "Esc with {held:?}");
        }
        assert!(!alert::presses_cancel(RETURN, none));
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

    pub fn run() {
        let main_thread = MainThreadMarker::new().expect("the checks don't run on the main thread");
        let checks: [Check; 5] = [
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
                "the_failure_message_names_the_repository_and_has_ok",
                the_failure_message_names_the_repository_and_has_ok,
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
