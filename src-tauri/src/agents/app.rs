//! The agents in the running app (BD-010): kept for the page's commands, told each answer of BD-009's checks, and told
//! to the main window each time they or the offer change. Nothing here starts a look of the coding tools.

use std::sync::{Arc, Mutex, MutexGuard};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use super::offer::Offer;
use super::roster::{Agent, Proposed, Roster, Start, Started, proposed};
use crate::coding_tools::Tool;
use crate::coding_tools::view::{RowView, Shown};
use crate::dock::Dock;
use crate::{MAIN_WINDOW, menu};

/// The event that carries the agents' view to the main window.
pub const AGENTS_EVENT: &str = "agents";

/// What the page gets: whether the choice is made, the agents, what a start would create, and the tools row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentsView {
    /// The view's number: each view is built under the lock with a greater one than the last, so the page can drop
    /// an older view that arrives after a newer one.
    pub serial: u64,
    pub chosen: bool,
    pub agents: Vec<Agent>,
    pub offer: Offer,
    /// The five tools, each with its last answer, or checking before its first.
    pub tools: Vec<RowView>,
    /// What **Start with this team** would create.
    pub team: Vec<Proposed>,
    /// What **Start with Builder** would create.
    pub one: Vec<Proposed>,
}

/// The roster and the last answer about each tool.
pub struct Agents {
    state: Mutex<Kept>,
    tell_not_saved: Box<dyn Fn() + Send + Sync>,
}

struct Kept {
    roster: Roster,
    tools: Vec<RowView>,
    /// The number of the last view built.
    serial: u64,
}

impl Agents {
    /// The agents of `roster`, before any tool has answered. `tell_not_saved` shows the alert of a failed start.
    pub fn new(roster: Roster, tell_not_saved: impl Fn() + Send + Sync + 'static) -> Agents {
        Agents {
            state: Mutex::new(Kept {
                roster,
                tools: checking(),
                serial: 0,
            }),
            tell_not_saved: Box::new(tell_not_saved),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Kept> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Whether the user has chosen how to start.
    pub fn chosen(&self) -> bool {
        self.lock().roster.chosen()
    }

    /// The view as it is now.
    pub fn view(&self) -> AgentsView {
        view_of(&mut self.lock())
    }

    /// BD-009's checks told new rows. A row still being checked keeps the tool's last answer.
    pub fn tools_told(&self, rows: &[RowView]) -> AgentsView {
        let mut kept = self.lock();
        for (last, row) in kept.tools.iter_mut().zip(rows) {
            if row.state != Shown::Checking {
                last.clone_from(row);
            }
        }
        view_of(&mut kept)
    }

    /// **Start**: creates the agents of `start` with the tools offered now. A failed save shows the alert.
    pub fn start(&self, start: Start) -> Started {
        let started = {
            let mut kept = self.lock();
            let offer = offer_of(&kept);
            kept.roster.start(start, offer)
        };
        if started == Started::NotSaved {
            (self.tell_not_saved)();
        }
        started
    }
}

/// Keeps the agents of `roster` for the page's commands. Call before the coding tools start, so their first answer
/// reaches the agents.
pub fn manage<R: Runtime>(app: &AppHandle<R>, roster: Roster) {
    let handle = app.clone();
    manage_with(app, roster, move || {
        // Shown later, on the main thread, so the page's command returns at once.
        if let Err(err) = handle.run_on_main_thread(native::tell_not_saved) {
            eprintln!("E6 Code could not tell that the agents couldn't be created: {err}");
        }
    });
}

/// As `manage`, with the alert of a failed start shown by `tell_not_saved`.
pub fn manage_with<R: Runtime>(
    app: &AppHandle<R>,
    roster: Roster,
    tell_not_saved: impl Fn() + Send + Sync + 'static,
) {
    app.manage(Arc::new(Agents::new(roster, tell_not_saved)));
}

/// BD-009's checks told new rows: the agents keep them and tell the main window.
pub fn tools_told<R: Runtime>(app: &AppHandle<R>, rows: &[RowView]) {
    if let Some(agents) = kept(app) {
        emit(app, &agents.tools_told(rows));
    }
}

/// Whether the choice is made. With no agents kept, as in a test of another slice, it counts as made.
pub fn chosen<R: Runtime>(app: &AppHandle<R>) -> bool {
    kept(app).is_none_or(|agents| agents.chosen())
}

/// **Start**, as the page's command and the menu bar's tests run it: on a start, tells the page and turns the places
/// on.
pub fn start<R: Runtime>(app: &AppHandle<R>, start: Start) -> Started {
    let Some(agents) = kept(app) else {
        return Started::CantCreate;
    };
    let started = agents.start(start);
    if started == Started::Created {
        emit(app, &agents.view());
        show_places(app);
    }
    started
}

/// Sets the Repository items for the dock as it is now, on the main thread, where the menu bar is changed.
fn show_places<R: Runtime>(app: &AppHandle<R>) {
    let handle = app.clone();
    let posted = app.run_on_main_thread(move || {
        if let Some(dock) = handle.try_state::<Arc<Dock>>() {
            let shown = dock.current();
            menu::show_repository_items(&handle, shown.view.repositories.len(), shown.view.open);
        }
    });
    if let Err(err) = posted {
        eprintln!("E6 Code could not update the Repository menu: {err}");
    }
}

/// The agents' view, for the page's first draw of 5b and of Settings › Agents.
#[tauri::command]
pub fn agents(agents: State<'_, Arc<Agents>>) -> AgentsView {
    agents.view()
}

/// **Start with this team** or **Start with Builder**.
#[tauri::command]
pub fn start_agents<R: Runtime>(app: AppHandle<R>, start: Start) -> Started {
    self::start(&app, start)
}

fn checking() -> Vec<RowView> {
    Tool::ALL
        .into_iter()
        .map(|tool| RowView {
            tool,
            state: Shown::Checking,
            version: None,
        })
        .collect()
}

/// The offer for the last answers about Claude Code and Codex.
fn offer_of(kept: &Kept) -> Offer {
    let answer = |tool: Tool| kept.tools.get(tool.index()).map(|row| row.state);
    Offer::from_answers(answer(Tool::ClaudeCode), answer(Tool::Codex))
}

/// The view of `kept`, with the next number.
fn view_of(kept: &mut Kept) -> AgentsView {
    kept.serial += 1;
    let offer = offer_of(kept);
    AgentsView {
        serial: kept.serial,
        chosen: kept.roster.chosen(),
        agents: kept.roster.agents().to_vec(),
        offer,
        tools: kept.tools.clone(),
        team: proposed(Start::Team, offer),
        one: proposed(Start::One, offer),
    }
}

fn emit<R: Runtime>(app: &AppHandle<R>, view: &AgentsView) {
    if let Err(err) = app.emit_to(MAIN_WINDOW, AGENTS_EVENT, view) {
        eprintln!("E6 Code could not show the agents: {err}");
    }
}

fn kept<R: Runtime>(app: &AppHandle<R>) -> Option<Arc<Agents>> {
    app.try_state::<Arc<Agents>>()
        .map(|agents| Arc::clone(&agents))
}

/// The alert of a failed start, on the main thread.
#[cfg(target_os = "macos")]
mod native {
    use objc2::MainThreadMarker;

    use crate::alert;

    pub fn tell_not_saved() {
        if let Some(main_thread) = MainThreadMarker::new() {
            alert::tell_agents_not_created(main_thread);
        }
    }
}

/// Elsewhere than the Mac there is no alert.
#[cfg(not(target_os = "macos"))]
mod native {
    pub fn tell_not_saved() {
        eprintln!("{}", super::NOT_CREATED);
    }
}

/// The alert of a failed start.
pub const NOT_CREATED: &str = "The agents couldn't be created. Try again.";

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use serde_json::{Value, json};
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{
        INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
    };
    use tauri::webview::InvokeRequest;
    use tauri::{App, Listener, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

    use super::{AGENTS_EVENT, chosen, manage_with, tools_told};
    use crate::agents::roster::Roster;
    use crate::coding_tools::Tool;
    use crate::coding_tools::testing::{Bench, Folder};
    use crate::coding_tools::view::{RowView, Shown};
    use crate::dock::{MainWindow, PLACE_EVENT, Window};
    use crate::menu::Place;
    use crate::{MAIN_WINDOW, commands};

    struct Started {
        app: App<MockRuntime>,
        main: WebviewWindow<MockRuntime>,
        told: Arc<Mutex<Vec<Value>>>,
        alerts: Arc<AtomicUsize>,
    }

    /// The app with the agents of `folder` kept (none for a roster that can't be saved), the events it tells the main
    /// window recorded, and the alerts of a failed start counted.
    fn started(folder: Option<&Folder>) -> Started {
        let app = mock_builder()
            .invoke_handler(commands())
            .build(mock_context(noop_assets()))
            .expect("the mock app doesn't build");
        let main = WebviewWindowBuilder::new(&app, MAIN_WINDOW, WebviewUrl::default())
            .build()
            .expect("the mock window doesn't build");
        let alerts = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&alerts);
        let roster = Roster::load(folder.map(Folder::path), false);
        manage_with(app.handle(), roster, move || {
            counted.fetch_add(1, Ordering::SeqCst);
        });
        let told: Arc<Mutex<Vec<Value>>> = Arc::default();
        let heard = Arc::clone(&told);
        app.listen_any(AGENTS_EVENT, move |event| {
            heard
                .lock()
                .unwrap()
                .push(serde_json::from_str(event.payload()).unwrap());
        });
        Started {
            app,
            main,
            told,
            alerts,
        }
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

    /// The five rows, with Claude Code and Codex as given and the other three not found.
    fn rows(claude_code: Shown, codex: Shown) -> Vec<RowView> {
        Tool::ALL
            .into_iter()
            .map(|tool| RowView {
                tool,
                state: match tool {
                    Tool::ClaudeCode => claude_code,
                    Tool::Codex => codex,
                    _ => Shown::NotFound,
                },
                version: None,
            })
            .collect()
    }

    fn serial(view: &Value) -> u64 {
        view["serial"].as_u64().unwrap()
    }

    fn states(view: &Value) -> Vec<&str> {
        view["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["state"].as_str().unwrap())
            .collect()
    }

    fn names(agents: &Value) -> Vec<(&str, &str, Value)> {
        agents
            .as_array()
            .unwrap()
            .iter()
            .map(|agent| {
                (
                    agent["name"].as_str().unwrap(),
                    agent["role"].as_str().unwrap(),
                    agent["tool"].clone(),
                )
            })
            .collect()
    }

    /// Criterion 6: before both tools have a first answer nothing can start, and the tools read checking.
    #[test]
    fn before_the_first_answers_the_page_gets_both_starts_and_nothing_can_start() {
        let folder = Folder::new("agents-app-waiting");
        let started = started(Some(&folder));
        let view = sends(&started.main, "agents", json!({}));
        assert_eq!(view["chosen"], json!(false));
        assert_eq!(view["agents"], json!([]));
        assert_eq!(view["offer"], json!({ "kind": "waiting" }));
        assert_eq!(states(&view), ["checking"; 5]);
        assert_eq!(
            names(&view["team"]),
            [
                ("Builder", "Builds features", Value::Null),
                ("Reviewer", "Reviews pull requests", Value::Null),
                ("Fixer", "Fixes bugs", Value::Null),
                ("Ops", "Dependencies and CI", Value::Null),
                ("Scout", "Explores and plans", Value::Null),
            ]
        );
        assert_eq!(
            names(&view["one"]),
            [("Builder", "Builds, fixes and reviews", Value::Null)]
        );
        assert_eq!(
            view["team"][1]["look"],
            json!({ "character": 2, "colour": "hue-325" })
        );
        assert_eq!(
            sends(&started.main, "start_agents", json!({ "start": "team" })),
            json!("cantCreate")
        );
        assert_eq!(started.alerts.load(Ordering::SeqCst), 0);
        assert!(!chosen(started.app.handle()));
    }

    /// Criteria 4, 5 and 7: the page follows each answer, and a look that runs again keeps the last answers, so the
    /// chips and the offer don't flicker back to checking.
    #[test]
    fn the_page_follows_each_answer_and_a_new_look_keeps_the_last_one() {
        let folder = Folder::new("agents-app-follows");
        let started = started(Some(&folder));
        tools_told(started.app.handle(), &rows(Shown::Ready, Shown::SignedOut));
        let last = || started.told.lock().unwrap().last().cloned().unwrap();
        assert_eq!(
            last()["offer"],
            json!({ "kind": "every", "tool": "claudeCode" })
        );
        assert_eq!(
            names(&last()["one"]),
            [("Builder", "Builds, fixes and reviews", json!("claudeCode"))]
        );

        tools_told(
            started.app.handle(),
            &rows(Shown::Checking, Shown::Checking),
        );
        assert_eq!(
            states(&last()),
            ["ready", "signedOut", "notFound", "notFound", "notFound"]
        );
        assert_eq!(
            last()["offer"],
            json!({ "kind": "every", "tool": "claudeCode" })
        );

        tools_told(
            started.app.handle(),
            &rows(Shown::NotFound, Shown::Changeable),
        );
        assert_eq!(last()["offer"], json!({ "kind": "nothing" }));
        tools_told(started.app.handle(), &rows(Shown::NotFound, Shown::Found));
        assert_eq!(last()["offer"], json!({ "kind": "every", "tool": "codex" }));
        let mut asked = sends(&started.main, "agents", json!({}));
        let mut told = last();
        assert!(serial(&asked) > serial(&told));
        for view in [&mut asked, &mut told] {
            view.as_object_mut().unwrap().remove("serial");
        }
        assert_eq!(asked, told);
    }

    /// Criteria 3 and 8: Start creates the team once, also on a second quick press, tells the page and turns the
    /// places on. Before it, a place goes nowhere.
    #[test]
    fn start_creates_the_agents_once_and_then_the_places_work() {
        let folder = Folder::new("agents-app-start");
        let started = started(Some(&folder));
        let places = Arc::new(Mutex::new(Vec::new()));
        let heard = Arc::clone(&places);
        started.app.listen_any(PLACE_EVENT, move |event| {
            heard.lock().unwrap().push(event.payload().to_owned());
        });
        let window = MainWindow(started.app.handle().clone());
        tools_told(started.app.handle(), &rows(Shown::Ready, Shown::Ready));
        window.go_to(Place::Code);
        assert!(
            places.lock().unwrap().is_empty(),
            "a place went to the page before the choice"
        );

        assert_eq!(
            sends(&started.main, "start_agents", json!({ "start": "team" })),
            json!("created")
        );
        assert_eq!(
            sends(&started.main, "start_agents", json!({ "start": "one" })),
            json!("alreadyChosen")
        );
        let last = started.told.lock().unwrap().last().cloned().unwrap();
        assert_eq!(last["chosen"], json!(true));
        assert_eq!(
            names(&last["agents"]),
            [
                ("Builder", "Builds features", json!("codex")),
                ("Reviewer", "Reviews pull requests", json!("claudeCode")),
                ("Fixer", "Fixes bugs", json!("codex")),
                ("Ops", "Dependencies and CI", json!("claudeCode")),
                ("Scout", "Explores and plans", json!("claudeCode")),
            ]
        );
        assert!(chosen(started.app.handle()));
        window.go_to(Place::Code);
        assert_eq!(*places.lock().unwrap(), [r#""code""#]);
        assert_eq!(started.alerts.load(Ordering::SeqCst), 0);

        let again = Roster::load(Some(folder.path()), false);
        assert!(again.chosen());
        assert_eq!(again.agents().len(), 5);
    }

    /// Criterion 8: when the save fails, the alert shows once, the choice waits and no agent exists.
    #[test]
    fn a_start_that_cant_be_saved_shows_the_alert_and_changes_nothing() {
        let started = started(None);
        tools_told(started.app.handle(), &rows(Shown::Ready, Shown::Ready));
        let before = started.told.lock().unwrap().len();
        assert_eq!(
            sends(&started.main, "start_agents", json!({ "start": "team" })),
            json!("notSaved")
        );
        assert_eq!(started.alerts.load(Ordering::SeqCst), 1);
        assert_eq!(started.told.lock().unwrap().len(), before);
        let view = sends(&started.main, "agents", json!({}));
        assert_eq!(view["chosen"], json!(false));
        assert_eq!(view["agents"], json!([]));
        assert!(!chosen(started.app.handle()));
    }

    /// Each view has a greater number than the one built before it, whichever of the page's ask, a tool's answer or a
    /// start built it, so the page can drop an older view that arrives late.
    #[test]
    fn each_view_has_a_greater_number_than_the_last() {
        let folder = Folder::new("agents-app-serial");
        let started = started(Some(&folder));
        let last = || started.told.lock().unwrap().last().cloned().unwrap();
        let mut serials = vec![serial(&sends(&started.main, "agents", json!({})))];
        tools_told(started.app.handle(), &rows(Shown::Ready, Shown::Ready));
        serials.push(serial(&last()));
        serials.push(serial(&sends(&started.main, "agents", json!({}))));
        sends(&started.main, "start_agents", json!({ "start": "team" }));
        serials.push(serial(&last()));
        tools_told(started.app.handle(), &rows(Shown::Ready, Shown::NotFound));
        serials.push(serial(&last()));
        assert!(
            serials.windows(2).all(|pair| pair[0] < pair[1]),
            "the numbers don't grow: {serials:?}"
        );
    }

    /// Criterion 22: the coding tools' first answers reach the agents through their told rows, and asking for the
    /// agents or starting asks the stand-in Mac for no look of its own.
    #[test]
    fn the_agents_hear_the_coding_tools_and_never_ask_for_a_look() {
        let folder = Folder::new("agents-app-no-look");
        let bench = Bench::new("agents-app-no-look");
        bench.tool("codex", 0);
        let started = started(Some(&folder));
        crate::coding_tools::app::start(started.app.handle(), bench.mac(), bench.files());
        let deadline = Instant::now() + Duration::from_secs(10);
        while !started
            .told
            .lock()
            .unwrap()
            .last()
            .is_some_and(|view| view["offer"] == json!({ "kind": "every", "tool": "codex" }))
        {
            assert!(
                Instant::now() < deadline,
                "the agents never heard the tools' answers"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        let looks = *bench.looks.lock().unwrap();
        for _ in 0..3 {
            sends(&started.main, "agents", json!({}));
        }
        assert_eq!(
            sends(&started.main, "start_agents", json!({ "start": "one" })),
            json!("created")
        );
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(*bench.looks.lock().unwrap(), looks);
        let view = sends(&started.main, "agents", json!({}));
        assert_eq!(
            names(&view["agents"]),
            [("Builder", "Builds, fixes and reviews", json!("codex"))]
        );
    }
}
