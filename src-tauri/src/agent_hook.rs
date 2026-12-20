//! `rice.exe --agent-hook <agent>`: the process a coding agent starts as its
//! hook (docs/BACKEND.md §4 "Coding-Agents"): Claude Code directly, OpenCode
//! and Pi through rice's plugin. It forwards the payload to the running rice
//! and prints rice's answer in the agent's format.
//!
//! It always exits with 0 and prints nothing when in doubt (rice not running,
//! another program behind the pipe, any error), so the agent asks in the
//! terminal as usual: on Windows a failing permission hook can block the call.

use crate::ipc::connect;
use rice_core::agents::{self, MAX_MESSAGE, PipeAnswer, PipeMessage};
use std::io::{self, BufRead, BufReader, Read, Write};

/// Runs the hook; never panics past this point.
pub fn run(agent: &str) {
    let _ = std::panic::catch_unwind(|| forward(agent));
}

fn forward(agent: &str) -> Option<()> {
    let mut input = Vec::new();
    io::stdin().lock().take(MAX_MESSAGE).read_to_end(&mut input).ok()?;
    let payload: serde_json::Value = serde_json::from_slice(&input).ok()?;
    let message = match agent {
        "claude" => agents::claude_message(&payload)?,
        "opencode" | "pi" => agents::plugin_message(agent, &payload)?,
        _ => return None,
    };
    let answer = exchange(&rice_win::pipes::agent_pipe_name(), &message)?;
    let output = match agent {
        "claude" => agents::claude_answer(answer.decision)?.to_string(),
        _ => agents::plugin_answer(answer.decision).to_owned(),
    };
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{output}").ok()?;
    stdout.flush().ok()
}

/// Sends `message` to rice behind the pipe `name`; rice's answer to a
/// permission request (`None` for a status).
pub fn exchange(name: &str, message: &PipeMessage) -> Option<PipeAnswer> {
    let mut pipe = connect(name)?;
    let mut line = serde_json::to_vec(message).ok()?;
    line.push(b'\n');
    pipe.write_all(&line).ok()?;
    match message {
        PipeMessage::Status { .. } | PipeMessage::Settled { .. } => {
            // Returns once rice has read the message (FlushFileBuffers on a pipe).
            let _ = pipe.sync_all();
            None
        }
        PipeMessage::Permission { .. } => {
            let mut answer = String::new();
            BufReader::new(pipe.take(4096)).read_line(&mut answer).ok()?;
            serde_json::from_str(&answer).ok()
        }
    }
}
