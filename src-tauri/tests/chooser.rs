//! BD-003 criterion 21: the folder chooser fails in the real call that opens it, and the app keeps running and shows
//! the message. Here `+[NSOpenPanel openPanel]` is made to return nil, as macOS once did, and the chooser opens the
//! real way: the dock, the main window, the dialog plugin and rfd. AppKit wants the main thread, and the second check
//! runs the app's loop, so this file has its own `main` instead of the test harness. The nil panel exists only in this
//! test (decision 0004).

#[cfg(target_os = "macos")]
#[allow(dead_code)]
mod common;

fn main() {
    #[cfg(target_os = "macos")]
    macos::run();
}

#[cfg(target_os = "macos")]
mod macos {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::Path;
    use std::process::exit;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use e6_code::adding::{Flow, Tools};
    use e6_code::dock::{Dock, MainWindow, Shown};
    use e6_code::folder::Places;
    use e6_code::git::{Search, TIME_LIMIT};
    use e6_code::repositories::Repositories;
    use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
    use objc2::{class, sel};
    use serde_json::json;
    use tauri::RunEvent;
    use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};

    use crate::common::TempFolder;

    /// What `+[NSOpenPanel openPanel]` answers from now on: no panel.
    extern "C-unwind" fn no_panel(_class: &AnyClass, _sel: Sel) -> *mut AnyObject {
        std::ptr::null_mut()
    }

    fn make_open_panel_return_nil() {
        let method = class!(NSOpenPanel)
            .class_method(sel!(openPanel))
            .expect("NSOpenPanel has +openPanel");
        // SAFETY: `no_panel` takes the class and the selector and returns an object pointer, as +openPanel does.
        unsafe {
            method.set_implementation(std::mem::transmute::<
                extern "C-unwind" fn(&AnyClass, Sel) -> *mut AnyObject,
                Imp,
            >(no_panel));
        }
    }

    /// The message shows for the `serial`th time, and nothing was added.
    fn shows_the_message(shown: &Shown, serial: u64) {
        assert_eq!(
            serde_json::to_value(&shown.view.prompt).unwrap(),
            json!({ "kind": "chooserDidntOpen" }),
            "the message shows"
        );
        assert_eq!(shown.view.prompt_serial, serial, "the message is new");
        assert!(!shown.view.choosing, "the chooser isn't counted as open");
        assert!(shown.view.repositories.is_empty(), "nothing was added");
        assert!(shown.view.busy.is_none(), "nothing is being added");
    }

    /// ⌘O on the main thread, before the app's loop runs: the plugin opens the chooser right there.
    fn command_o_on_the_main_thread(dock: &Arc<Dock>) {
        let escaped = catch_unwind(AssertUnwindSafe(|| dock.add()));
        assert!(
            escaped.is_ok(),
            "the chooser's failure reached ⌘O, which would end the app"
        );
        shows_the_message(&dock.current(), 1);
    }

    /// The message's Try again, sent from another thread while the app's loop runs: the plugin opens the chooser in
    /// the loop, on the main thread, where a failure ends the app.
    fn try_again_from_another_thread(dock: &Arc<Dock>) {
        dock.choose_another();
        let waited = Instant::now();
        while dock.current().view.prompt_serial < 2 && waited.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(50));
        }
        shows_the_message(&dock.current(), 2);
    }

    fn report(name: &str, passed: bool) {
        println!("test {name} ... {}", if passed { "ok" } else { "FAILED" });
    }

    /// Reports, removes the test's data folder, and ends the test, which ends the app's loop too.
    fn finish(data: &Path, passed: usize, failed: usize) -> ! {
        let _ = std::fs::remove_dir_all(data);
        let outcome = if failed == 0 { "ok" } else { "FAILED" };
        println!("\ntest result: {outcome}. {passed} passed; {failed} failed");
        exit(if failed == 0 { 0 } else { 101 });
    }

    pub fn run() {
        make_open_panel_return_nil();
        let app = mock_builder()
            .plugin(tauri_plugin_dialog::init())
            .build(mock_context(noop_assets()))
            .expect("the app builds");
        let folder = TempFolder::new("chooser");
        let data = folder.path().to_path_buf();
        let dock = Dock::new(
            Flow::new(Repositories::load(&data, false)),
            MainWindow::<MockRuntime>(app.handle().clone()),
            || Tools::new(Search::this_mac(), Places::new(None, vec![]), TIME_LIMIT),
        );

        let first = catch_unwind(AssertUnwindSafe(|| command_o_on_the_main_thread(&dock))).is_ok();
        report("command_o_on_the_main_thread", first);
        let earlier = usize::from(first);

        let in_loop = Arc::clone(&dock);
        let loop_data = data.clone();
        let ran = catch_unwind(AssertUnwindSafe(move || {
            app.run(move |_, event| {
                if matches!(event, RunEvent::Ready) {
                    let dock = Arc::clone(&in_loop);
                    let data = loop_data.clone();
                    std::thread::spawn(move || {
                        let passed =
                            catch_unwind(AssertUnwindSafe(|| try_again_from_another_thread(&dock)))
                                .is_ok();
                        report("try_again_from_another_thread", passed);
                        finish(
                            &data,
                            earlier + usize::from(passed),
                            2 - earlier - usize::from(passed),
                        );
                    });
                }
            });
        }));
        if ran.is_err() {
            println!("the chooser's failure reached the app's loop, which would end the app");
        }
        report("try_again_from_another_thread", false);
        finish(&data, earlier, 2 - earlier);
    }
}
