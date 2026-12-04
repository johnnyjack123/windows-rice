//! `rice.exe --action <name>`: other programs (AutoHotkey, the Task
//! Scheduler, a Stream Deck …) trigger actions in the running rice
//! (docs/AUTOMATION.md). When something happens is up to them; rice only
//! carries the action out. This is the pipe protocol between the two.

use crate::contract::{ActionOutcome, RiceAction};
use serde::{Deserialize, Serialize};

/// Command-line flag; the action's name follows it.
pub const ACTION_FLAG: &str = "--action";
/// Version of the pipe protocol (first field of every request).
pub const PROTOCOL: u32 = 1;
/// Longest line either side sends.
pub const MAX_LINE: u64 = 4096;

/// Exit code: carried out, or there was nothing to do.
pub const EXIT_OK: i32 = 0;
/// Exit code: rice is not running or not ready yet; try again later.
pub const EXIT_NOT_READY: i32 = 1;
/// Exit code: unknown action (see [`RiceAction::ALL`]).
pub const EXIT_UNKNOWN: i32 = 2;

/// The request, one JSON line per connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionRequest {
    pub v: u32,
    pub action: RiceAction,
}

/// rice's answer, one JSON line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionReply {
    Done,
    Unchanged,
    /// The island did not answer in time (still loading, reloading).
    NotReady,
    /// Another protocol version or an action this rice does not know.
    Rejected,
}

impl ActionReply {
    /// The reply for what the island reported (`None`: no answer in time).
    pub fn from_outcome(outcome: Option<ActionOutcome>) -> Self {
        match outcome {
            Some(ActionOutcome::Done) => Self::Done,
            Some(ActionOutcome::Unchanged) => Self::Unchanged,
            None => Self::NotReady,
        }
    }

    /// Exit code of `rice.exe --action`; `None` = rice did not answer.
    pub fn exit_code(reply: Option<Self>) -> i32 {
        match reply {
            Some(Self::Done | Self::Unchanged) => EXIT_OK,
            Some(Self::Rejected) => EXIT_UNKNOWN,
            Some(Self::NotReady) | None => EXIT_NOT_READY,
        }
    }

    /// One line for whoever reads the output.
    pub fn describe(reply: Option<Self>) -> &'static str {
        match reply {
            Some(Self::Done) => "done",
            Some(Self::Unchanged) => "nothing to do",
            Some(Self::NotReady) => "rice is not ready yet; try again",
            Some(Self::Rejected) => "rice does not know this action",
            None => "rice is not running",
        }
    }
}

/// The action a command line asks for: `Ok(None)` without [`ACTION_FLAG`],
/// `Err` with an unknown or missing name.
pub fn from_args(args: &[String]) -> Result<Option<RiceAction>, String> {
    let Some(position) = args.iter().position(|arg| arg == ACTION_FLAG) else {
        return Ok(None);
    };
    let name = args.get(position + 1).map_or("", String::as_str);
    RiceAction::parse(name).map(Some).ok_or_else(|| {
        let known: Vec<&str> = RiceAction::ALL.iter().map(|action| action.name()).collect();
        format!("unknown action {name:?}; known: {}", known.join(", "))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| (*arg).to_owned()).collect()
    }

    #[test]
    fn reads_the_action_from_the_command_line() {
        assert_eq!(from_args(&args(&["--action", "pomodoro.start"])), Ok(Some(RiceAction::PomodoroStart)));
        assert_eq!(from_args(&args(&["--quit"])), Ok(None));
        assert!(from_args(&args(&["--action", "pomodoro.go"])).unwrap_err().contains("pomodoro.start"));
        assert!(from_args(&args(&["--action"])).is_err());
    }

    #[test]
    fn names_match_the_wire() {
        for action in RiceAction::ALL {
            assert_eq!(serde_json::to_value(action).unwrap(), action.name());
            assert_eq!(RiceAction::parse(action.name()), Some(action));
        }
        let line = r#"{"v":1,"action":"pomodoro.stop"}"#;
        assert_eq!(serde_json::from_str::<ActionRequest>(line).unwrap().action, RiceAction::PomodoroStop);
        assert!(serde_json::from_str::<ActionRequest>(r#"{"v":1,"action":"shell.run"}"#).is_err());
    }

    #[test]
    fn exit_codes_tell_scripts_whether_to_retry() {
        assert_eq!(ActionReply::exit_code(Some(ActionReply::Done)), EXIT_OK);
        assert_eq!(ActionReply::exit_code(Some(ActionReply::Unchanged)), EXIT_OK);
        assert_eq!(ActionReply::exit_code(Some(ActionReply::NotReady)), EXIT_NOT_READY);
        assert_eq!(ActionReply::exit_code(None), EXIT_NOT_READY);
        assert_eq!(ActionReply::exit_code(Some(ActionReply::Rejected)), EXIT_UNKNOWN);
        assert_eq!(ActionReply::from_outcome(None), ActionReply::NotReady);
        assert_eq!(serde_json::to_string(&ActionReply::NotReady).unwrap(), r#""not_ready""#);
    }
}
