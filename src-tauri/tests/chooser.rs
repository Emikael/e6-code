//! BD-003 criterion 21: the folder chooser fails in the real call that opens it, and the app keeps running and shows
//! the message. Here `+[NSOpenPanel openPanel]` is made to return nil, as macOS once did, and ⌘O goes the real way:
//! the dock, the main window, the dialog plugin and rfd. AppKit wants the main thread, so this file has its own `main`
//! instead of the test harness. The nil panel exists only in this test (decision 0004).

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

    use crate::common::TempFolder;
    use e6_code::adding::{Flow, Tools};
    use e6_code::dock::{Dock, MainWindow};
    use e6_code::folder::Places;
    use e6_code::git::{Search, TIME_LIMIT};
    use e6_code::repositories::Repositories;
    use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
    use objc2::{class, sel};
    use serde_json::json;
    use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};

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

    pub fn run() {
        make_open_panel_return_nil();
        let app = mock_builder()
            .plugin(tauri_plugin_dialog::init())
            .build(mock_context(noop_assets()))
            .expect("the app builds");
        let data = TempFolder::new("chooser");
        let dock = Dock::new(
            Flow::new(Repositories::load(data.path(), false)),
            MainWindow::<MockRuntime>(app.handle().clone()),
            || Tools::new(Search::this_mac(), Places::new(None, vec![]), TIME_LIMIT),
        );

        let escaped = catch_unwind(AssertUnwindSafe(|| dock.add()));

        assert!(
            escaped.is_ok(),
            "the chooser's failure reached the app, which would end"
        );
        let shown = dock.current();
        assert_eq!(
            serde_json::to_value(&shown.view.prompt).unwrap(),
            json!({ "kind": "chooserDidntOpen" }),
            "the message shows"
        );
        assert!(!shown.view.choosing, "the chooser isn't counted as open");
        assert!(shown.view.repositories.is_empty(), "nothing was added");
        assert!(shown.view.busy.is_none(), "nothing is being added");
        println!("chooser: 1 passed");
    }
}
