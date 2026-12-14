//! The coding tools in the running app: kept for the page's commands, looked for at start, on focus and as Settings
//! opens, and told to the main window each time a row changes. Looks and **Sign in** run off the thread that asks.

use std::sync::Arc;

use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use super::actions::SignInFiles;
use super::look::Reason;
use super::service::{CodingTools, Mac};
use super::view::RowView;
use super::{Runs, Tool};
use crate::MAIN_WINDOW;

/// The event that carries the five rows to the main window.
pub const ROWS_EVENT: &str = "coding-tools";

/// Keeps the coding tools for the page's commands and starts the look of the app's start on another thread.
pub fn start<R: Runtime>(app: &AppHandle<R>, mac: Box<dyn Mac>, files: SignInFiles) {
    let handle = app.clone();
    let tools = Arc::new(CodingTools::new(mac, files, move |rows| {
        if let Err(err) = handle.emit_to(MAIN_WINDOW, ROWS_EVENT, rows) {
            eprintln!("E6 Code could not show the coding tools: {err}");
        }
    }));
    app.manage(Arc::clone(&tools));
    in_background(&tools, |tools| tools.look(Reason::AppStart));
}

/// The main window got focus: looks again on another thread, unless one runs or the last one was too recent.
pub fn window_focused<R: Runtime>(app: &AppHandle<R>) {
    if let Some(tools) = app.try_state::<Arc<CodingTools>>() {
        in_background(&tools, |tools| tools.look(Reason::Focus));
    }
}

/// The app quits: removes what **Sign in** left.
pub fn quit<R: Runtime>(app: &AppHandle<R>) {
    if let Some(tools) = app.try_state::<Arc<CodingTools>>() {
        tools.quit();
    }
}

/// Settings opens: gives the rows as they are, and looks again on another thread.
#[tauri::command]
pub fn coding_tools(tools: State<'_, Arc<CodingTools>>) -> Vec<RowView> {
    let rows = tools.rows();
    in_background(&tools, |tools| tools.look(Reason::SettingsOpened));
    rows
}

/// **Check again**.
#[tauri::command]
pub fn check_tools_again(tools: State<'_, Arc<CodingTools>>) {
    in_background(&tools, |tools| tools.look(Reason::CheckAgain));
}

/// **Get**: opens the tool's own page.
#[tauri::command]
pub fn get_tool(tools: State<'_, Arc<CodingTools>>, tool: Tool) {
    tools.get(tool);
}

/// **Sign in**, which judges the program on the disk first.
#[tauri::command]
pub fn sign_in_tool(tools: State<'_, Arc<CodingTools>>, tool: Runs) {
    in_background(&tools, move |tools| tools.sign_in(tool));
}

/// Runs `work` on another thread.
fn in_background<T>(
    tools: &Arc<CodingTools>,
    work: impl FnOnce(&CodingTools) -> T + Send + 'static,
) {
    off_thread(new_thread, tools, work);
}

/// Starts `run` on a new thread of its own.
fn new_thread(run: Box<dyn FnOnce() + Send>) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("looking for the coding tools".to_owned())
        .spawn(run)
        .map(drop)
}

/// Runs `work` on the thread that `spawn` starts. When no thread can start, `work` runs here.
fn off_thread<T>(
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<()>,
    tools: &Arc<CodingTools>,
    work: impl FnOnce(&CodingTools) -> T + Send + 'static,
) {
    let moved = Arc::clone(tools);
    let work = std::sync::Mutex::new(Some(work));
    let work = Arc::new(work);
    let unstarted = Arc::clone(&work);
    let started = spawn(Box::new(move || run_once(&work, &moved)));
    if let Err(err) = started {
        eprintln!("E6 Code could not look for the coding tools on another thread: {err}");
        run_once(&unstarted, tools);
    }
}

fn run_once<W: FnOnce(&CodingTools) -> T, T>(
    work: &std::sync::Mutex<Option<W>>,
    tools: &CodingTools,
) {
    let taken = work
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take();
    if let Some(work) = taken {
        work(tools);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use serde_json::{Value, json};
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{
        INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
    };
    use tauri::webview::InvokeRequest;
    use tauri::{
        App, Listener, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
    };

    use super::{ROWS_EVENT, off_thread, quit, start};
    use crate::coding_tools::service::CodingTools;
    use crate::coding_tools::testing::{Bench, Opened};
    use crate::{MAIN_WINDOW, commands, main_window_event};

    fn app() -> (App<MockRuntime>, WebviewWindow<MockRuntime>) {
        let app = mock_builder()
            .invoke_handler(commands())
            .build(mock_context(noop_assets()))
            .expect("the mock app doesn't build");
        let main = WebviewWindowBuilder::new(&app, MAIN_WINDOW, WebviewUrl::default())
            .build()
            .expect("the mock window doesn't build");
        (app, main)
    }

    fn sends(window: &WebviewWindow<MockRuntime>, command: &str, args: Value) -> Value {
        let request = InvokeRequest {
            cmd: command.to_owned(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "tauri://localhost".parse().unwrap(),
            body: InvokeBody::Json(args),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.to_owned(),
        };
        get_ipc_response(window, request)
            .unwrap_or_else(|err| panic!("the core refused {command}: {err}"))
            .deserialize()
            .unwrap()
    }

    fn eventually(what: &str, done: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !done() {
            assert!(Instant::now() < deadline, "never {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn states(rows: &Value) -> Vec<String> {
        rows.as_array()
            .unwrap()
            .iter()
            .map(|row| row["state"].as_str().unwrap().to_owned())
            .collect()
    }

    /// Repeats `act` until the Mac has been asked for a look more than `before` times: a look that is asked for while
    /// another runs, or a focus within 10 seconds of the last look, starts none.
    fn looked(bench: &Bench, what: &str, before: usize, act: impl Fn()) -> usize {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            act();
            let tried = Instant::now() + Duration::from_millis(200);
            while Instant::now() < tried {
                let asked = *bench.looks.lock().unwrap();
                if asked > before {
                    return asked;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(Instant::now() < deadline, "never {what}");
        }
    }

    /// Sends `command` from another thread while the test holds the Mac, and checks that it returns all the same.
    fn returns_while_held(
        bench: &Bench,
        main: &WebviewWindow<MockRuntime>,
        command: &str,
        args: Value,
    ) {
        std::thread::scope(|scope| {
            let held = bench.held.lock().unwrap();
            let sent = scope.spawn(|| sends(main, command, args));
            eventually(&format!("returned from {command}"), || sent.is_finished());
            drop(held);
        });
    }

    /// BD-009: the window's thread never waits on a look or a judgement. The page gets the rows when it asks and each
    /// time they change; Check again, focus, Get and Sign in reach the coding tools by the names the page sends.
    #[test]
    fn the_page_gets_the_rows_and_reaches_each_action_without_waiting_on_a_look() {
        let bench = Bench::new("app");
        let codex = bench.tool("codex", 1);
        let (app, main) = app();
        let told: Arc<Mutex<Vec<Value>>> = Arc::default();
        let heard = Arc::clone(&told);
        app.listen_any(ROWS_EVENT, move |event| {
            heard
                .lock()
                .unwrap()
                .push(serde_json::from_str(event.payload()).unwrap());
        });

        // The start's look waits while the test holds the Mac, and start and Settings' ask return all the same.
        let held = bench.held.lock().unwrap();
        start(app.handle(), bench.mac(), bench.files());
        let rows = sends(&main, "coding_tools", json!({}));
        assert_eq!(states(&rows), ["checking"; 5]);
        eventually("looked at start", || *bench.looks.lock().unwrap() == 1);
        drop(held);
        let signed_out = |rows: &Value| states(rows)[1] == "signedOut";
        eventually("told the settled rows", || {
            told.lock().unwrap().last().is_some_and(signed_out)
        });
        assert!(signed_out(&sends(&main, "coding_tools", json!({}))));

        // Opening Settings, Check again and focus each ask for a look on another thread.
        let tools = app.state::<Arc<CodingTools>>();
        let asked = looked(&bench, "looked as Settings opened", 1, || {
            sends(&main, "coding_tools", json!({}));
        });
        let asked = looked(&bench, "looked on Check again", asked, || {
            returns_while_held(&bench, &main, "check_tools_again", json!({}));
        });
        returns_while_held(&bench, &main, "sign_in_tool", json!({ "tool": "codex" }));
        let opened = Arc::new(Mutex::new(Vec::new()));
        eventually("opened Sign in", || {
            opened.lock().unwrap().extend(bench.opened());
            !opened.lock().unwrap().is_empty()
        });
        {
            let opened = opened.lock().unwrap();
            let [Opened::Terminal(file)] = &opened[..] else {
                panic!("{opened:?}");
            };
            let text = std::fs::read_to_string(file).unwrap();
            assert!(text.contains(&codex.display().to_string()), "{text}");
        }
        looked(&bench, "looked on focus", asked, || {
            tools.forget_last_look();
            main_window_event(&main.as_ref().window(), &WindowEvent::Focused(true));
        });

        sends(&main, "get_tool", json!({ "tool": "openCode" }));
        assert_eq!(
            bench.opened(),
            [Opened::Page("https://opencode.ai/docs/".into())]
        );

        let left = bench
            .files()
            .write(
                crate::coding_tools::Runs::Codex,
                &crate::coding_tools::finder::Launch::made(
                    "/bin/echo".into(),
                    "echo".into(),
                    Vec::new(),
                    Vec::new(),
                ),
                "/bin".as_ref(),
            )
            .unwrap();
        quit(app.handle());
        assert!(!left.exists(), "quitting left the Sign in file");
    }

    #[test]
    fn work_that_gets_no_thread_of_its_own_is_dropped_not_run_on_the_asking_thread() {
        let bench = Bench::new("app-no-thread");
        let tools = Arc::new(CodingTools::new(bench.mac(), bench.files(), |_| {}));
        let ran = Arc::new(Mutex::new(false));
        let marked = Arc::clone(&ran);
        off_thread(
            |_| Err(std::io::Error::other("no thread")),
            &tools,
            move |_| *marked.lock().unwrap() = true,
        );
        assert!(!*ran.lock().unwrap());
        assert_eq!(*bench.looks.lock().unwrap(), 0);
    }
}
