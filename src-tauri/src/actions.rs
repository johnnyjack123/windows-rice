//! Actions other programs trigger (docs/AUTOMATION.md). `rice.exe --action
//! <name>` connects to a pipe only this user can open; rice hands the action
//! to the island (`actions://run`), which carries it out and answers with
//! `actions_done`. The automation itself (when to start a pomodoro …) lives
//! in the calling program, not in rice.

use crate::state::{AppState, Locked};
use rice_core::actions::{ActionCall, ActionReply, ActionRequest, MAX_LINE};
use rice_core::contract::{ActionOutcome, ActionRun, events};
use rice_win::pipes::action_pipe_name;
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::NamedPipeServer;
use tokio::sync::oneshot;

/// How long the island may take; it answers at once unless it is still loading.
const ANSWER_WITHIN: Duration = Duration::from_secs(3);

/// Actions waiting for the island's answer.
#[derive(Default)]
pub struct Actions {
    pending: Mutex<HashMap<String, oneshot::Sender<ActionOutcome>>>,
    next_id: AtomicU64,
}

/// Opens the pipe for `rice.exe --action`.
pub fn start(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let name = action_pipe_name();
        let serving = crate::ipc::serve(&name, "actions", move |client| {
            let app = app.clone();
            async move { converse(&app, client).await }
        });
        if let Err(error) = serving.await {
            log::warn!("actions: pipe server stopped ({error})");
        }
    });
}

/// One connection: one request, one reply.
async fn converse(app: &AppHandle, pipe: NamedPipeServer) -> io::Result<()> {
    let (read, mut write) = tokio::io::split(pipe);
    let mut line = Vec::new();
    tokio::io::BufReader::new(read).take(MAX_LINE).read_until(b'\n', &mut line).await?;
    let call = serde_json::from_slice::<ActionRequest>(&line).ok().and_then(|request| request.call());
    let reply = match call {
        Some(call) => run(app, call).await,
        None => ActionReply::Rejected,
    };
    let mut answer = serde_json::to_vec(&reply).map_err(io::Error::other)?;
    answer.push(b'\n');
    write.write_all(&answer).await?;
    write.flush().await
}

/// Hands the action to the island and waits for its answer.
async fn run(app: &AppHandle, ActionCall { action, minutes }: ActionCall) -> ActionReply {
    let state = app.state::<AppState>();
    let id = format!("x{}", state.actions.next_id.fetch_add(1, Ordering::Relaxed) + 1);
    let (sender, answer) = oneshot::channel();
    state.actions.pending.locked().insert(id.clone(), sender);
    let _ = app.emit(events::ACTIONS_RUN, ActionRun { id: id.clone(), action, minutes });
    let outcome = tokio::time::timeout(ANSWER_WITHIN, answer).await.ok().and_then(Result::ok);
    state.actions.pending.locked().remove(&id);
    let reply = ActionReply::from_outcome(outcome);
    log::info!("actions: {} → {reply:?}", action.name());
    reply
}

/// `actions_done`; a late answer (rice already replied "not ready") is dropped.
pub fn done(app: &AppHandle, id: &str, outcome: ActionOutcome) {
    if let Some(sender) = app.state::<AppState>().actions.pending.locked().remove(id) {
        let _ = sender.send(outcome);
    }
}

/// `rice.exe --action <name>`: asks the running rice and returns the exit
/// code (`rice_core::actions::EXIT_*`). The output only shows where stdout
/// is redirected: release builds have no console.
pub fn run_cli(call: ActionCall) -> i32 {
    let reply = request(&action_pipe_name(), call);
    println!("rice: {}: {}", call.action.name(), ActionReply::describe(reply));
    ActionReply::exit_code(reply)
}

/// Sends the call to rice behind the pipe `name`; its reply, if any.
fn request(name: &str, call: ActionCall) -> Option<ActionReply> {
    let mut pipe = crate::ipc::connect(name)?;
    let mut line = serde_json::to_vec(&ActionRequest::new(call)).ok()?;
    line.push(b'\n');
    pipe.write_all(&line).ok()?;
    let mut reply = String::new();
    BufReader::new(pipe.take(MAX_LINE)).read_line(&mut reply).ok()?;
    serde_json::from_str(&reply).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc::create;
    use rice_core::actions::PROTOCOL;
    use rice_core::contract::RiceAction;
    use rice_win::pipes::UserOnly;

    const START: ActionCall = ActionCall { action: RiceAction::PomodoroStart, minutes: None };

    #[test]
    fn asks_rice_through_its_pipe() {
        let name = format!(r"\\.\pipe\rice-actions-test-{}", std::process::id());
        let mut security = UserOnly::new().unwrap();
        tauri::async_runtime::block_on(async {
            let server = create(&name, &mut security, true).unwrap();
            let client_name = name.clone();
            let client = tauri::async_runtime::spawn_blocking(move || request(&client_name, START));
            server.connect().await.unwrap();
            let (read, mut write) = tokio::io::split(server);
            let mut line = Vec::new();
            tokio::io::BufReader::new(read).take(MAX_LINE).read_until(b'\n', &mut line).await.unwrap();
            let request: ActionRequest = serde_json::from_slice(&line).unwrap();
            assert_eq!(request, ActionRequest { v: PROTOCOL, action: RiceAction::PomodoroStart, minutes: None });
            write.write_all(b"\"unchanged\"\n").await.unwrap();
            drop(write);
            assert_eq!(client.await.unwrap(), Some(ActionReply::Unchanged));
        });
        // Nobody serves the name any more: rice is not running.
        assert_eq!(request(&name, START), None);
    }
}
