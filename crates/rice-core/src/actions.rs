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
/// Exit code: unknown action (see [`RiceAction::ALL`]) or a wrong argument.
pub const EXIT_UNKNOWN: i32 = 2;
/// Longest timer `timer.start` sets: one day.
pub const MAX_MINUTES: u32 = 24 * 60;

/// One action as a command line asks for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionCall {
    pub action: RiceAction,
    /// Only for actions that take minutes ([`RiceAction::takes_minutes`]).
    pub minutes: Option<u32>,
}

impl ActionCall {
    /// Whether the minutes fit the action: present exactly when it takes
    /// some, and between 1 and [`MAX_MINUTES`].
    pub fn is_valid(self) -> bool {
        match self.minutes {
            Some(minutes) => self.action.takes_minutes() && (1..=MAX_MINUTES).contains(&minutes),
            None => !self.action.takes_minutes(),
        }
    }
}

/// The request, one JSON line per connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionRequest {
    pub v: u32,
    pub action: RiceAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
}

impl ActionRequest {
    /// The request for `call` in the current protocol.
    pub fn new(call: ActionCall) -> Self {
        Self { v: PROTOCOL, action: call.action, minutes: call.minutes }
    }

    /// The call it carries, if rice can carry it out.
    pub fn call(&self) -> Option<ActionCall> {
        let call = ActionCall { action: self.action, minutes: self.minutes };
        (self.v == PROTOCOL && call.is_valid()).then_some(call)
    }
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
            Some(Self::Rejected) => "rice does not know this action or its argument",
            None => "rice is not running",
        }
    }
}

/// The action a command line asks for (`--action timer.start 10` for one
/// that takes minutes): `Ok(None)` without [`ACTION_FLAG`], `Err` with an
/// unknown or missing name or wrong minutes.
pub fn from_args(args: &[String]) -> Result<Option<ActionCall>, String> {
    let Some(position) = args.iter().position(|arg| arg == ACTION_FLAG) else {
        return Ok(None);
    };
    let name = args.get(position + 1).map_or("", String::as_str);
    let action = RiceAction::parse(name).ok_or_else(|| {
        let known: Vec<&str> = RiceAction::ALL.iter().map(|action| action.name()).collect();
        format!("unknown action {name:?}; known: {}", known.join(", "))
    })?;
    let minutes = match args.get(position + 2) {
        Some(value) if action.takes_minutes() => Some(value.parse::<u32>().map_err(|_| format!("{name}: {value:?} is not a number of minutes"))?),
        Some(value) => return Err(format!("{name} takes no argument, got {value:?}")),
        None => None,
    };
    let call = ActionCall { action, minutes };
    if !call.is_valid() {
        return Err(format!("{name} needs a number of minutes from 1 to {MAX_MINUTES}, e.g. --action {name} 10"));
    }
    Ok(Some(call))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| (*arg).to_owned()).collect()
    }

    #[test]
    fn reads_the_action_from_the_command_line() {
        let start = ActionCall { action: RiceAction::PomodoroStart, minutes: None };
        assert_eq!(from_args(&args(&["--action", "pomodoro.start"])), Ok(Some(start)));
        assert_eq!(from_args(&args(&["--quit"])), Ok(None));
        assert!(from_args(&args(&["--action", "pomodoro.go"])).unwrap_err().contains("pomodoro.start"));
        assert!(from_args(&args(&["--action"])).is_err());
    }

    #[test]
    fn only_timers_take_minutes() {
        let timer = ActionCall { action: RiceAction::TimerStart, minutes: Some(10) };
        assert_eq!(from_args(&args(&["--action", "timer.start", "10"])), Ok(Some(timer)));
        assert!(from_args(&args(&["--action", "timer.start"])).unwrap_err().contains("minutes"));
        assert!(from_args(&args(&["--action", "timer.start", "0"])).is_err());
        assert!(from_args(&args(&["--action", "timer.start", "1441"])).is_err());
        assert!(from_args(&args(&["--action", "timer.start", "ten"])).is_err());
        assert!(from_args(&args(&["--action", "media.next", "3"])).is_err());

        let request = ActionRequest::new(timer);
        assert_eq!(serde_json::to_string(&request).unwrap(), r#"{"v":1,"action":"timer.start","minutes":10}"#);
        assert_eq!(request.call(), Some(timer));
        // The pipe checks again: another program may write the request itself.
        let bare: ActionRequest = serde_json::from_str(r#"{"v":1,"action":"timer.start"}"#).unwrap();
        assert_eq!(bare.call(), None);
        let extra: ActionRequest = serde_json::from_str(r#"{"v":1,"action":"media.toggle","minutes":3}"#).unwrap();
        assert_eq!(extra.call(), None);
        let future: ActionRequest = serde_json::from_str(r#"{"v":2,"action":"media.toggle"}"#).unwrap();
        assert_eq!(future.call(), None);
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
