//! The agents in the running app (BD-010): kept for the page's commands, told each answer of BD-009's checks, and told
//! to the main window each time they or the offer change. Nothing here starts a look of the coding tools.

use std::sync::{Arc, Mutex, MutexGuard};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use super::offer::{self, Offer};
use super::roster::{Agent, AgentName, Changed, Proposed, Roster, Start, Started, proposed};
use crate::coding_tools::view::{RowView, Shown};
use crate::coding_tools::{Runs, Tool};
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
    /// What **Add an agent** starts with.
    pub next: Proposed,
}

/// The answer to a question in an alert: true for the action, false for Cancel. Dropped unanswered, it counts as Cancel.
pub type Answer = Box<dyn FnOnce(bool) + Send>;

/// The native alerts of the agents.
pub trait Alerts: Send + Sync + 'static {
    /// Asks "Remove Fixer?" for the agent `name`.
    fn confirm_removal(&self, name: String, answer: Answer);

    /// Says the agents of a start couldn't be created.
    fn tell_not_created(&self);

    /// Says a change in Settings › Agents couldn't be saved.
    fn tell_not_saved(&self);
}

/// What **Remove…** did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Removed {
    /// The user chose Remove, and the agent is gone.
    Removed,
    /// The user chose Cancel: nothing changed.
    Cancelled,
    /// The save failed: nothing changed.
    NotSaved,
    /// The agent the page asked about isn't there any more, as it was: renamed, changed or removed meanwhile.
    Gone,
}

/// The roster and the last answer about each tool.
pub struct Agents {
    state: Mutex<Kept>,
    alerts: Box<dyn Alerts>,
}

struct Kept {
    roster: Roster,
    tools: Vec<RowView>,
    /// The number of the last view built.
    serial: u64,
}

impl Agents {
    /// The agents of `roster`, before any tool has answered, with their alerts shown by `alerts`.
    pub fn new(roster: Roster, alerts: impl Alerts) -> Agents {
        Agents {
            state: Mutex::new(Kept {
                roster,
                tools: checking(),
                serial: 0,
            }),
            alerts: Box::new(alerts),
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
            self.alerts.tell_not_created();
        }
        started
    }

    /// **Save** of a rename.
    pub fn rename(&self, name: &str, to: &str) -> Changed {
        let Some(to) = AgentName::parse(to) else {
            return Changed::Refused;
        };
        self.change(|kept| kept.roster.rename(name, &to))
    }

    /// A choice in an agent's tool menu: a tool that can be given now, or the agent's own.
    pub fn set_tool(&self, name: &str, tool: Runs) -> Changed {
        self.change(|kept| {
            let own = kept
                .roster
                .agents()
                .iter()
                .any(|agent| agent.name == name && agent.tool == tool);
            if own || can_give(kept, tool) {
                kept.roster.set_tool(name, tool)
            } else {
                Changed::Refused
            }
        })
    }

    /// **Add** of a new row, once both tools have answered and with a tool that can be given now.
    pub fn add(&self, name: &str, role: &str, tool: Runs) -> Changed {
        let Some(name) = AgentName::parse(name) else {
            return Changed::Refused;
        };
        self.change(|kept| {
            if offer_of(kept).can_create() && can_give(kept, tool) {
                kept.roster.add(&name, role, tool)
            } else {
                Changed::Refused
            }
        })
    }

    /// **Remove…**: asks first, and on Remove removes the agent asked about, as it was when asked.
    pub async fn remove(&self, name: String) -> Removed {
        let Some(key) = self.lock().roster.key(&name) else {
            return Removed::Gone;
        };
        let (sender, mut answer) = tauri::async_runtime::channel(1);
        self.alerts.confirm_removal(
            name.clone(),
            Box::new(move |remove| {
                // The command waits for this one answer, so the channel has room for it.
                let _ = sender.try_send(remove);
            }),
        );
        if answer.recv().await != Some(true) {
            return Removed::Cancelled;
        }
        match self.change(|kept| kept.roster.remove(&key)) {
            Changed::Saved => Removed::Removed,
            Changed::Refused => Removed::Gone,
            Changed::NotSaved => Removed::NotSaved,
        }
    }

    /// Makes a change under the lock, and shows the alert when it couldn't be saved.
    fn change(&self, change: impl FnOnce(&mut Kept) -> Changed) -> Changed {
        let changed = change(&mut self.lock());
        if changed == Changed::NotSaved {
            self.alerts.tell_not_saved();
        }
        changed
    }
}

/// Keeps the agents of `roster` for the page's commands. Call before the coding tools start, so their first answer
/// reaches the agents.
pub fn manage<R: Runtime>(app: &AppHandle<R>, roster: Roster) {
    manage_with(app, roster, NativeAlerts(app.clone()));
}

/// As `manage`, with the alerts shown by `alerts`.
pub fn manage_with<R: Runtime>(app: &AppHandle<R>, roster: Roster, alerts: impl Alerts) {
    app.manage(Arc::new(Agents::new(roster, alerts)));
}

/// The alerts as macOS shows them, each on the main thread, so a command doesn't wait for one.
struct NativeAlerts<R: Runtime>(AppHandle<R>);

impl<R: Runtime> NativeAlerts<R> {
    fn on_main_thread(&self, what: &str, run: impl FnOnce() + Send + 'static) {
        if let Err(err) = self.0.run_on_main_thread(run) {
            eprintln!("E6 Code could not {what}: {err}");
        }
    }
}

impl<R: Runtime> Alerts for NativeAlerts<R> {
    fn confirm_removal(&self, name: String, answer: Answer) {
        // Not run, the answer is dropped, which counts as Cancel.
        self.on_main_thread("ask before removing an agent", move || {
            answer(native::confirm_removal(&name));
        });
    }

    fn tell_not_created(&self) {
        self.on_main_thread(
            "tell that the agents couldn't be created",
            native::tell_not_created,
        );
    }

    fn tell_not_saved(&self) {
        self.on_main_thread(
            "tell that a change couldn't be saved",
            native::tell_not_saved,
        );
    }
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

/// **Save** of a rename in Settings › Agents.
#[tauri::command]
pub fn rename_agent<R: Runtime>(app: AppHandle<R>, name: &str, to: &str) -> Changed {
    changed(&app, |agents| agents.rename(name, to))
}

/// A choice in an agent's tool menu.
#[tauri::command]
pub fn set_agent_tool<R: Runtime>(app: AppHandle<R>, name: &str, tool: Runs) -> Changed {
    changed(&app, |agents| agents.set_tool(name, tool))
}

/// **Add** of a new row in Settings › Agents. The first agent makes the choice, which turns the places on.
#[tauri::command]
pub fn add_agent<R: Runtime>(app: AppHandle<R>, name: &str, role: &str, tool: Runs) -> Changed {
    changed(&app, |agents| agents.add(name, role, tool))
}

/// **Remove…** in Settings › Agents. Async, so that the command waits for the alert off the main thread.
#[tauri::command]
pub async fn remove_agent<R: Runtime>(app: AppHandle<R>, name: String) -> Removed {
    let Some(agents) = kept(&app) else {
        return Removed::Gone;
    };
    let removed = agents.remove(name).await;
    if removed == Removed::Removed {
        emit(&app, &agents.view());
    }
    removed
}

/// Runs a change of Settings › Agents. A saved one is told to the page, and turns the places on when it made the
/// choice.
fn changed<R: Runtime>(app: &AppHandle<R>, change: impl FnOnce(&Agents) -> Changed) -> Changed {
    let Some(agents) = kept(app) else {
        return Changed::Refused;
    };
    let was_chosen = agents.chosen();
    let changed = change(&agents);
    if changed == Changed::Saved {
        emit(app, &agents.view());
        if !was_chosen {
            show_places(app);
        }
    }
    changed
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

/// Whether `tool` can be given now, by its last answer.
fn can_give(kept: &Kept, tool: Runs) -> bool {
    let tool = match tool {
        Runs::ClaudeCode => Tool::ClaudeCode,
        Runs::Codex => Tool::Codex,
    };
    kept.tools
        .get(tool.index())
        .is_some_and(|row| offer::can_be_given(row.state))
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
        next: kept.roster.next_member(offer),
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

/// The agents' alerts, on the main thread.
#[cfg(target_os = "macos")]
mod native {
    use objc2::MainThreadMarker;

    use crate::alert;

    pub fn confirm_removal(name: &str) -> bool {
        MainThreadMarker::new()
            .is_some_and(|main_thread| alert::confirm_agent_removal(main_thread, name))
    }

    pub fn tell_not_created() {
        if let Some(main_thread) = MainThreadMarker::new() {
            alert::tell_agents_not_created(main_thread);
        }
    }

    pub fn tell_not_saved() {
        if let Some(main_thread) = MainThreadMarker::new() {
            alert::tell_change_not_saved(main_thread);
        }
    }
}

/// Elsewhere than the Mac there is no alert, and nothing is removed.
#[cfg(not(target_os = "macos"))]
mod native {
    pub fn confirm_removal(_name: &str) -> bool {
        false
    }

    pub fn tell_not_created() {
        eprintln!("{}", super::NOT_CREATED);
    }

    pub fn tell_not_saved() {
        eprintln!("{}", super::NOT_SAVED);
    }
}

/// The alert of a failed start.
pub const NOT_CREATED: &str = "The agents couldn't be created. Try again.";

/// The alert of a change in Settings › Agents that couldn't be saved.
pub const NOT_SAVED: &str = "The change couldn't be saved. Try again.";

/// The removal question's title: "Remove Fixer?"
pub fn removal_title(name: &str) -> String {
    format!("Remove {name}?")
}

/// The removal question's text.
pub const REMOVAL_TEXT: &str =
    "Its tasks stay, with its name and look. It can't be given new work.";

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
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

    use super::{AGENTS_EVENT, Alerts, Answer, chosen, manage_with, tools_told};
    use crate::agents::roster::{AGENTS_FILE, Changed, Roster};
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
        alerts: Arc<Alerted>,
    }

    /// What the stand-in alerts showed, and the answers they give to the questions in turn. With no answer left, a
    /// question's answer is dropped.
    #[derive(Default)]
    struct Alerted {
        asked: Mutex<Vec<String>>,
        answers: Mutex<VecDeque<bool>>,
        /// Runs while the next question is open, before its answer.
        meanwhile: Mutex<Option<Box<dyn FnOnce() + Send>>>,
        not_created: AtomicUsize,
        not_saved: AtomicUsize,
    }

    struct StandIn(Arc<Alerted>);

    impl Alerts for StandIn {
        fn confirm_removal(&self, name: String, answer: Answer) {
            self.0.asked.lock().unwrap().push(name);
            let meanwhile = self.0.meanwhile.lock().unwrap().take();
            if let Some(meanwhile) = meanwhile {
                meanwhile();
            }
            if let Some(remove) = self.0.answers.lock().unwrap().pop_front() {
                answer(remove);
            }
        }

        fn tell_not_created(&self) {
            self.0.not_created.fetch_add(1, Ordering::SeqCst);
        }

        fn tell_not_saved(&self) {
            self.0.not_saved.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// The app with the agents of `folder` kept (none for a roster that can't be saved), the events it tells the main
    /// window recorded, and its alerts shown by stand-ins.
    fn started(folder: Option<&Folder>) -> Started {
        let app = mock_builder()
            .invoke_handler(commands())
            .build(mock_context(noop_assets()))
            .expect("the mock app doesn't build");
        let main = WebviewWindowBuilder::new(&app, MAIN_WINDOW, WebviewUrl::default())
            .build()
            .expect("the mock window doesn't build");
        let alerts = Arc::new(Alerted::default());
        let roster = Roster::load(folder.map(Folder::path), false);
        manage_with(app.handle(), roster, StandIn(Arc::clone(&alerts)));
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
        assert_eq!(started.alerts.not_created.load(Ordering::SeqCst), 0);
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
        assert_eq!(started.alerts.not_created.load(Ordering::SeqCst), 0);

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
        assert_eq!(started.alerts.not_created.load(Ordering::SeqCst), 1);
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

    fn last(started: &Started) -> Value {
        started.told.lock().unwrap().last().cloned().unwrap()
    }

    fn told(started: &Started) -> usize {
        started.told.lock().unwrap().len()
    }

    /// The app of `folder` with both tools ready, after a start with `start`.
    fn after_start(folder: &Folder, start: &str) -> Started {
        let started = started(Some(folder));
        tools_told(started.app.handle(), &rows(Shown::Ready, Shown::Ready));
        assert_eq!(
            sends(&started.main, "start_agents", json!({ "start": start })),
            json!("created")
        );
        started
    }

    /// Criteria 12, 13 and 15: a rename, a tool choice and an add are saved and told to the page, with what Add an
    /// agent starts with next. A refused change tells the page nothing.
    #[test]
    fn settings_changes_are_saved_and_told_to_the_page() {
        let folder = Folder::new("agents-app-changes");
        let started = after_start(&folder, "one");
        let view = sends(&started.main, "agents", json!({}));
        assert_eq!(
            view["next"],
            json!({
                "name": "Reviewer",
                "role": "Reviews pull requests",
                "tool": "claudeCode",
                "look": { "character": 2, "colour": "hue-325" }
            })
        );

        let rename = json!({ "name": "Builder", "to": " Maker " });
        assert_eq!(sends(&started.main, "rename_agent", rename), json!("saved"));
        assert_eq!(names(&last(&started)["agents"])[0].0, "Maker");
        let tool = json!({ "name": "Maker", "tool": "claudeCode" });
        assert_eq!(sends(&started.main, "set_agent_tool", tool), json!("saved"));
        assert_eq!(last(&started)["agents"][0]["tool"], json!("claudeCode"));
        let add = json!({ "name": "Reviewer", "role": "", "tool": "codex" });
        assert_eq!(sends(&started.main, "add_agent", add), json!("saved"));
        assert_eq!(
            names(&last(&started)["agents"]),
            [
                ("Maker", "Builds, fixes and reviews", json!("claudeCode")),
                ("Reviewer", "", json!("codex")),
            ]
        );
        assert_eq!(last(&started)["next"]["name"], json!("Fixer"));

        let before = told(&started);
        let refused = json!({ "name": "Maker", "to": "reviewer" });
        assert_eq!(
            sends(&started.main, "rename_agent", refused),
            json!("refused")
        );
        assert_eq!(told(&started), before);
        assert_eq!(started.alerts.not_saved.load(Ordering::SeqCst), 0);
        let again = Roster::load(Some(folder.path()), false);
        assert_eq!(again.agents()[0].name, "Maker");
        assert_eq!(again.agents().len(), 2);
    }

    /// Criterion 13: the menu gives only a tool that can be given now, and the agent's own tool stays a choice.
    /// Criterion 16: with neither tool to give, or before their first answers, nothing can be added.
    #[test]
    fn only_a_tool_that_can_be_given_is_taken() {
        let folder = Folder::new("agents-app-given");
        let started = started(Some(&folder));
        let add = |tool: &str| {
            sends(
                &started.main,
                "add_agent",
                json!({ "name": "Critic", "role": "", "tool": tool }),
            )
        };
        assert_eq!(add("codex"), json!("refused"));
        tools_told(
            started.app.handle(),
            &rows(Shown::NotFound, Shown::Changeable),
        );
        assert_eq!(add("codex"), json!("refused"));
        assert_eq!(add("claudeCode"), json!("refused"));
        assert!(Roster::load(Some(folder.path()), false).agents().is_empty());

        tools_told(
            started.app.handle(),
            &rows(Shown::SignedOut, Shown::NotFound),
        );
        assert_eq!(add("codex"), json!("refused"));
        assert_eq!(add("claudeCode"), json!("saved"));
        let tool = |tool: &str| {
            sends(
                &started.main,
                "set_agent_tool",
                json!({ "name": "Critic", "tool": tool }),
            )
        };
        assert_eq!(tool("codex"), json!("refused"));
        tools_told(started.app.handle(), &rows(Shown::NotFound, Shown::Found));
        assert_eq!(tool("claudeCode"), json!("saved"));
        assert_eq!(tool("codex"), json!("saved"));
        assert_eq!(tool("claudeCode"), json!("refused"));
    }

    /// Criterion 10: an agent added in Settings before the choice makes it, and the places work.
    #[test]
    fn an_agent_added_before_the_choice_makes_it() {
        let folder = Folder::new("agents-app-add-first");
        let started = started(Some(&folder));
        tools_told(started.app.handle(), &rows(Shown::Ready, Shown::Ready));
        assert!(!chosen(started.app.handle()));
        let add = json!({ "name": "Solo", "role": "Does it all", "tool": "codex" });
        assert_eq!(sends(&started.main, "add_agent", add), json!("saved"));
        assert!(chosen(started.app.handle()));
        assert_eq!(last(&started)["chosen"], json!(true));
        assert!(Roster::load(Some(folder.path()), false).chosen());
    }

    /// Criterion 14: Remove… asks first. Cancel, Esc and an alert that never answers change nothing; Remove takes the
    /// agent away, also after a restart. An agent that isn't there isn't asked about.
    #[test]
    fn remove_asks_first_and_only_remove_removes() {
        let folder = Folder::new("agents-app-remove");
        let started = after_start(&folder, "team");
        let remove = || sends(&started.main, "remove_agent", json!({ "name": "Fixer" }));
        let before = told(&started);
        started.alerts.answers.lock().unwrap().push_back(false);
        assert_eq!(remove(), json!("cancelled"));
        assert_eq!(remove(), json!("cancelled"));
        assert_eq!(told(&started), before);
        assert_eq!(Roster::load(Some(folder.path()), false).agents().len(), 5);

        started.alerts.answers.lock().unwrap().push_back(true);
        assert_eq!(remove(), json!("removed"));
        assert_eq!(
            names(&last(&started)["agents"])
                .iter()
                .map(|agent| agent.0)
                .collect::<Vec<_>>(),
            ["Builder", "Reviewer", "Ops", "Scout"]
        );
        assert_eq!(
            *started.alerts.asked.lock().unwrap(),
            ["Fixer", "Fixer", "Fixer"]
        );
        assert_eq!(remove(), json!("gone"));
        assert_eq!(started.alerts.asked.lock().unwrap().len(), 3);
        let again = Roster::load(Some(folder.path()), false);
        assert_eq!(again.agents().len(), 4);
        assert!(again.chosen());
    }

    /// The agents in the file of `folder`, as the page gets them.
    fn on_disk(folder: &Folder) -> Value {
        json!(Roster::load(Some(folder.path()), false).agents())
    }

    fn kept_agents(started: &Started) -> Value {
        sends(&started.main, "agents", json!({}))["agents"].clone()
    }

    /// Criterion 17: a change answers saved only when the file holds it, and not saved only when the file is as it
    /// was, also in a folder that takes a new file but can't be read.
    #[test]
    fn a_change_answers_what_the_file_holds() {
        let changes = [
            ("rename_agent", json!({ "name": "Fixer", "to": "Mender" })),
            (
                "set_agent_tool",
                json!({ "name": "Fixer", "tool": "claudeCode" }),
            ),
            ("remove_agent", json!({ "name": "Fixer" })),
            (
                "add_agent",
                json!({ "name": "Critic", "role": "", "tool": "codex" }),
            ),
        ];
        for mode in [0o300, 0o333] {
            for (command, args) in &changes {
                let folder = Folder::new(&format!("agents-app-holds-{mode:o}-{command}"));
                let started = after_start(&folder, "team");
                started.alerts.answers.lock().unwrap().push_back(true);
                let file = folder.path().join(AGENTS_FILE);
                let text = fs::read_to_string(&file).unwrap();
                let before = kept_agents(&started);
                fs::set_permissions(folder.path(), fs::Permissions::from_mode(mode)).unwrap();
                let answer = sends(&started.main, command, args.clone());
                fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o755)).unwrap();
                let case = format!("{command} in a folder of mode {mode:o}");
                match answer.as_str().unwrap() {
                    "saved" | "removed" => {
                        assert_eq!(kept_agents(&started), on_disk(&folder), "{case}");
                    }
                    "notSaved" => {
                        assert_eq!(
                            fs::read_to_string(&file).unwrap(),
                            text,
                            "{case}: the file changed"
                        );
                        assert_eq!(kept_agents(&started), before, "{case}");
                    }
                    other => panic!("{case} answered {other}"),
                }
            }
        }
    }

    /// Criterion 14: Remove removes the agent asked about or none. When, while "Remove Fixer?" is open, Fixer is
    /// renamed and another agent takes the name, the yes finds the agent gone and both stay, also after a restart.
    #[test]
    fn remove_takes_only_the_agent_asked_about() {
        let folder = Folder::new("agents-app-remove-renamed");
        let started = after_start(&folder, "team");
        let app = started.app.handle().clone();
        *started.alerts.meanwhile.lock().unwrap() = Some(Box::new(move || {
            assert_eq!(
                super::rename_agent(app.clone(), "Fixer", "Mender"),
                Changed::Saved
            );
            assert_eq!(super::rename_agent(app, "Builder", "Fixer"), Changed::Saved);
        }));
        started.alerts.answers.lock().unwrap().push_back(true);
        assert_eq!(
            sends(&started.main, "remove_agent", json!({ "name": "Fixer" })),
            json!("gone")
        );
        let names_in = |agents: &Value| -> Vec<String> {
            names(agents)
                .iter()
                .map(|agent| agent.0.to_owned())
                .collect()
        };
        let all = ["Fixer", "Reviewer", "Mender", "Ops", "Scout"];
        assert_eq!(names_in(&kept_agents(&started)), all);
        assert_eq!(names_in(&on_disk(&folder)), all);
    }

    /// Criteria 12 and 15: a name that looks empty, holds a control character or a direction mark, hides an invisible
    /// character beside another agent's name, or is another agent's name once case is folded in full is refused, for
    /// a rename and an add alike. Names in other scripts are still taken.
    #[test]
    fn names_that_hide_or_pass_for_another_are_refused() {
        let folder = Folder::new("agents-app-names");
        let started = after_start(&folder, "team");
        let add = |name: &str| {
            sends(
                &started.main,
                "add_agent",
                json!({ "name": name, "role": "", "tool": "codex" }),
            )
        };
        assert_eq!(add("Λογοσ"), json!("saved"));
        assert_eq!(add("Straße"), json!("saved"));
        let hidden = [
            "\u{200B}",
            "\u{FEFF}",
            "\u{2060}\u{200D}",
            "\u{3164}",
            "Mend\ner",
            "Mend\0er",
            "Mend\u{202E}er",
            "Fixer\u{200B}",
            "Fix\u{00AD}er",
            "\u{FEFF}Fixer",
            "Opſ",
            "Λογος",
            "STRASSE",
            "strasse",
            "STRA\u{1E9E}E",
            "Mend\u{2028}er",
            "Mend\u{2029}er",
            "Mend\u{061C}er",
            "Mend\u{180E}er",
            "Mend\u{180B}er",
            "Mend\u{034F}er",
            "Mend\u{17B4}er",
            "Fixer\u{FE0F}",
            "Fixer\u{E0100}",
            "Fixer\u{E0041}",
            "Mend\u{FFF9}er",
            "Mend\u{1D173}er",
        ];
        let mut probes: Vec<String> = hidden.into_iter().map(String::from).collect();
        for mark in [
            0x2065, 0x206A, 0x206F, 0xFFF0, 0xFFF8, 0x1BCA0, 0x1BCA3, 0xE0080, 0xE00FF, 0xE01F0,
            0xE0FFF,
        ] {
            let mark = char::from_u32(mark).unwrap();
            probes.push(mark.to_string());
            probes.push(format!("Fixer{mark}"));
        }
        for name in &probes {
            assert_eq!(add(name), json!("refused"), "add {name:?}");
            let rename = json!({ "name": "Scout", "to": name });
            assert_eq!(
                sends(&started.main, "rename_agent", rename),
                json!("refused"),
                "rename to {name:?}"
            );
        }
        let names: Vec<String> = Roster::load(Some(folder.path()), false)
            .agents()
            .iter()
            .map(|agent| agent.name.clone())
            .collect();
        assert_eq!(
            names,
            [
                "Builder",
                "Reviewer",
                "Fixer",
                "Ops",
                "Scout",
                "Λογοσ",
                "Straße"
            ]
        );
    }

    /// Criterion 17: a rename, a tool choice, an add and a removal that can't be saved each show the alert once, and
    /// the page keeps what was saved.
    #[test]
    fn a_change_that_cant_be_saved_shows_the_alert() {
        let folder = Folder::new("agents-app-not-saved");
        let started = after_start(&folder, "team");
        let saved = sends(&started.main, "agents", json!({}))["agents"].clone();
        let before = told(&started);
        fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o555)).unwrap();
        let rename = json!({ "name": "Fixer", "to": "Mender" });
        assert_eq!(
            sends(&started.main, "rename_agent", rename),
            json!("notSaved")
        );
        let tool = json!({ "name": "Fixer", "tool": "claudeCode" });
        assert_eq!(
            sends(&started.main, "set_agent_tool", tool),
            json!("notSaved")
        );
        let add = json!({ "name": "Critic", "role": "", "tool": "codex" });
        assert_eq!(sends(&started.main, "add_agent", add), json!("notSaved"));
        started.alerts.answers.lock().unwrap().push_back(true);
        assert_eq!(
            sends(&started.main, "remove_agent", json!({ "name": "Fixer" })),
            json!("notSaved")
        );
        fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(started.alerts.not_saved.load(Ordering::SeqCst), 4);
        assert_eq!(started.alerts.not_created.load(Ordering::SeqCst), 0);
        assert_eq!(told(&started), before);
        assert_eq!(sends(&started.main, "agents", json!({}))["agents"], saved);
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
