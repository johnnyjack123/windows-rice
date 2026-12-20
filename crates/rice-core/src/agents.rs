//! Coding agents asking for permission through the island
//! (docs/BACKEND.md §4 "Coding-Agents"): the pipe protocol between a hook
//! process and rice, readable descriptions of tool calls, Claude Code's hook
//! payloads and answers, rice's entries in Claude Code's settings, and the
//! plugin files rice puts into OpenCode and Pi.

use crate::contract::{AgentStatusState, ToolKind};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Version of the pipe protocol (first field of every message).
pub const PROTOCOL: u32 = 1;
/// Longest message a hook may send (tool inputs can carry whole files).
pub const MAX_MESSAGE: u64 = 1024 * 1024;
/// Command-line flag that turns rice.exe into a hook process.
pub const HOOK_FLAG: &str = "--agent-hook";

const DETAIL_MAX: usize = 600;
const SUMMARY_MAX: usize = 160;
const MESSAGE_MAX: usize = 300;

/// One message from a hook process to rice, one JSON line per connection.
/// `subagent` names the subagent a call comes from (`None`: the main agent).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PipeMessage {
    /// The agent waits for the user's decision; rice answers with a [`PipeAnswer`].
    Permission { v: u32, agent: String, session: String, subagent: Option<String>, cwd: String, tool: String, input: Value },
    /// Fire and forget: the main agent finished or waits for input, so none
    /// of its requests waits any more.
    Status { v: u32, agent: String, session: String, cwd: String, state: AgentStatusState, message: Option<String> },
    /// Fire and forget: these calls have their results. A request still
    /// shown for one of them was answered in the agent's own prompt.
    Settled { v: u32, agent: String, session: String, subagent: Option<String>, calls: Vec<Call> },
}

/// A tool call as the island shows it: tool and [`describe`]d detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Call {
    pub tool: String,
    pub detail: String,
}

/// How the user decided in the island.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Allow,
    Deny,
    /// Leave it to the agent's own prompt in the terminal.
    Terminal,
}

/// rice's answer to [`PipeMessage::Permission`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PipeAnswer {
    pub decision: Decision,
}

/// What a tool call does, and its most telling argument (command, path, URL).
/// Knows the tools of Claude Code (`Bash`, `Edit` …), OpenCode (`shell`,
/// `edit` …) and Pi (`bash`, `write` …); OpenCode questions without a known
/// call carry the permission's `resources` instead.
pub fn describe(tool: &str, input: &Value) -> (ToolKind, String) {
    let field = |names: &[&str]| {
        names.iter().find_map(|n| input[*n].as_str()).map(str::to_owned).unwrap_or_else(|| {
            let resources = input["resources"].as_array().into_iter().flatten().filter_map(Value::as_str);
            resources.collect::<Vec<_>>().join(" · ")
        })
    };
    let paths = ["file_path", "filePath", "notebook_path", "path"];
    let (kind, detail) = match tool.to_ascii_lowercase().as_str() {
        "bash" | "powershell" | "shell" => (ToolKind::Command, field(&["command"])),
        "edit" | "multiedit" | "notebookedit" | "patch" | "apply_patch" => (ToolKind::Edit, field(&paths)),
        "write" => (ToolKind::Write, field(&paths)),
        "read" | "glob" | "grep" | "ls" | "list" | "find" => (ToolKind::Read, field(&["file_path", "filePath", "pattern", "path"])),
        "webfetch" | "fetch" => (ToolKind::Fetch, field(&["url"])),
        "websearch" => (ToolKind::Fetch, field(&["query"])),
        _ => match tool.strip_prefix("mcp__").and_then(|rest| rest.split_once("__")) {
            Some((server, name)) => (ToolKind::Mcp, format!("{server} · {name}")),
            None => (ToolKind::Other, format!("{tool} {}", compact(input))),
        },
    };
    (kind, clip(detail.trim(), DETAIL_MAX))
}

/// The agent's own words for what a tool call does (Claude Code's
/// `description` of a command or subagent).
pub fn summary(input: &Value) -> Option<String> {
    input["description"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(|s| clip(s, SUMMARY_MAX))
}

/// Last folder of a working directory, shown as the project.
pub fn project_name(cwd: &str) -> String {
    cwd.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(cwd).to_owned()
}

fn compact(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Object(map) if map.is_empty() => String::new(),
        other => other.to_string(),
    }
}

/// Cuts `text` after `max` characters (never inside a character).
pub fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_owned(),
    }
}

/// The pipe message for a Claude Code hook payload; `None` for events rice
/// does not show.
pub fn claude_message(payload: &Value) -> Option<PipeMessage> {
    let text = |name: &str| payload[name].as_str().unwrap_or_default().to_owned();
    let (agent, session, cwd) = ("claude".to_owned(), text("session_id"), text("cwd"));
    let subagent = payload["agent_id"].as_str().map(str::to_owned);
    match payload["hook_event_name"].as_str()? {
        "PermissionRequest" => Some(PipeMessage::Permission {
            v: PROTOCOL,
            agent,
            session,
            subagent,
            cwd,
            tool: payload["tool_name"].as_str()?.to_owned(),
            input: payload["tool_input"].clone(),
        }),
        // Claude Code lets a permission hook run on when the user answers in
        // the terminal; only the finished calls tell rice.
        "PostToolBatch" => Some(PipeMessage::Settled {
            v: PROTOCOL,
            agent,
            session,
            subagent,
            calls: payload["tool_calls"]
                .as_array()?
                .iter()
                .filter_map(|call| {
                    let tool = call["tool_name"].as_str()?;
                    Some(Call { tool: tool.to_owned(), detail: describe(tool, &call["tool_input"]).1 })
                })
                .collect(),
        }),
        "Stop" => Some(PipeMessage::Status {
            v: PROTOCOL,
            agent,
            session,
            cwd,
            state: AgentStatusState::Done,
            message: payload["last_assistant_message"].as_str().map(|m| clip(m.trim(), MESSAGE_MAX)).filter(|m| !m.is_empty()),
        }),
        "Notification" if payload["notification_type"].as_str() == Some("idle_prompt") => Some(PipeMessage::Status {
            v: PROTOCOL,
            agent,
            session,
            cwd,
            state: AgentStatusState::Waiting,
            message: None,
        }),
        _ => None,
    }
}

/// What the hook prints for Claude Code; `None` leaves the decision to
/// Claude Code's own prompt.
pub fn claude_answer(decision: Decision) -> Option<Value> {
    let decision = match decision {
        Decision::Allow => json!({ "behavior": "allow" }),
        Decision::Deny => json!({ "behavior": "deny", "message": "The user denied this in rice." }),
        Decision::Terminal => return None,
    };
    Some(json!({ "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": decision } }))
}

/// The pipe message for a line from rice's OpenCode plugin or Pi extension
/// (`{"event": "permission" | "status", "session", "cwd", …}`); `None` for
/// anything else. Their questions never come from a subagent rice could tell apart.
pub fn plugin_message(agent: &str, payload: &Value) -> Option<PipeMessage> {
    let text = |name: &str| payload[name].as_str().unwrap_or_default().to_owned();
    let (agent, session, cwd) = (agent.to_owned(), text("session"), text("cwd"));
    match payload["event"].as_str()? {
        "permission" => Some(PipeMessage::Permission {
            v: PROTOCOL,
            agent,
            session,
            subagent: None,
            cwd,
            tool: payload["tool"].as_str().filter(|t| !t.is_empty())?.to_owned(),
            input: payload["input"].clone(),
        }),
        "status" => Some(PipeMessage::Status {
            v: PROTOCOL,
            agent,
            session,
            cwd,
            state: match payload["state"].as_str()? {
                "done" => AgentStatusState::Done,
                "waiting" => AgentStatusState::Waiting,
                _ => return None,
            },
            message: payload["message"].as_str().map(|m| clip(m.trim(), MESSAGE_MAX)).filter(|m| !m.is_empty()),
        }),
        _ => None,
    }
}

/// What the hook prints for rice's plugins. "terminal" tells them the user
/// wants to answer there; no output at all means rice was not reachable.
pub fn plugin_answer(decision: Decision) -> &'static str {
    match decision {
        Decision::Allow => "allow",
        Decision::Deny => "deny",
        Decision::Terminal => "terminal",
    }
}

/// First line of every plugin file rice writes; files without it are not rice's.
pub const PLUGIN_MARKER: &str = "// rice: coding-agent bridge.";

/// rice's OpenCode plugin (`plugins\rice.js`), starting `exe` as its hook.
pub fn opencode_plugin(exe: &str) -> String {
    with_exe(include_str!("../assets/opencode-plugin.js"), exe)
}

/// rice's Pi extension (`extensions\rice.ts`), starting `exe` as its hook.
pub fn pi_extension(exe: &str) -> String {
    with_exe(include_str!("../assets/pi-extension.ts"), exe)
}

fn with_exe(template: &str, exe: &str) -> String {
    // A JSON string is a valid JavaScript string literal.
    template.replace("__RICE_EXE__", &json!(exe).to_string())
}

/// Whether a plugin file is one rice wrote (and may replace or delete).
pub fn is_rice_plugin(text: &str) -> bool {
    text.trim_start_matches('\u{feff}').starts_with(PLUGIN_MARKER)
}

/// Hook events rice registers in Claude Code: (event, matcher, timeout in s).
/// A permission may wait for the user; the others only report and run in
/// the background (`async`), so Claude Code never waits for them.
const CLAUDE_HOOKS: [(&str, Option<&str>, u64); 4] = [
    ("PermissionRequest", Some("*"), 600),
    ("PostToolBatch", None, 10),
    ("Stop", None, 10),
    ("Notification", Some("idle_prompt"), 10),
];

/// Whether a hook handler is one of rice's.
fn is_ours(handler: &Value) -> bool {
    handler["args"].as_array().is_some_and(|args| args.first().and_then(Value::as_str) == Some(HOOK_FLAG))
}

/// rice's handlers in Claude Code's settings, each as `[event, matcher, handler]`, sorted.
fn our_hooks(settings: &Value) -> Vec<Value> {
    let mut found: Vec<Value> = settings["hooks"]
        .as_object()
        .into_iter()
        .flatten()
        .flat_map(|(event, groups)| {
            groups.as_array().into_iter().flatten().flat_map(move |group| {
                let handlers = group["hooks"].as_array().into_iter().flatten().filter(|h| is_ours(h));
                handlers.map(move |handler| json!([event, group.get("matcher"), handler]))
            })
        })
        .collect();
    found.sort_by_cached_key(Value::to_string);
    found
}

/// Whether Claude Code's settings contain rice's hooks.
pub fn claude_connected(settings: &Value) -> bool {
    !our_hooks(settings).is_empty()
}

/// Whether the settings hold this rice's hooks (`exe`) from an older version;
/// hooks of another rice.exe are none of its business.
pub fn claude_outdated(settings: &Value, exe: &str) -> bool {
    let found = our_hooks(settings);
    let mut current = json!({});
    if found.is_empty() || !found.iter().all(|hook| hook[2]["command"] == exe) || claude_connect(&mut current, exe).is_err() {
        return false;
    }
    found != our_hooks(&current)
}

/// Adds rice's hooks (exec form: `exe --agent-hook claude`, no shell), after
/// removing older ones. Everything else stays as it is.
pub fn claude_connect(settings: &mut Value, exe: &str) -> Result<(), String> {
    claude_disconnect(settings);
    let root = settings.as_object_mut().ok_or("settings.json is not a JSON object")?;
    let hooks = root.entry("hooks").or_insert_with(|| json!({})).as_object_mut().ok_or("\"hooks\" is not an object")?;
    for (event, matcher, timeout) in CLAUDE_HOOKS {
        let groups = hooks.entry(event).or_insert_with(|| json!([])).as_array_mut().ok_or(format!("\"hooks.{event}\" is not a list"))?;
        let mut handler = json!({ "type": "command", "command": exe, "args": [HOOK_FLAG, "claude"], "timeout": timeout });
        if event != "PermissionRequest" {
            handler["async"] = json!(true);
        }
        let mut group = json!({ "hooks": [handler] });
        if let Some(matcher) = matcher {
            group["matcher"] = json!(matcher);
        }
        groups.push(group);
    }
    Ok(())
}

/// Removes rice's hooks, and the groups and lists that only held them.
pub fn claude_disconnect(settings: &mut Value) -> bool {
    let Some(hooks) = settings.get_mut("hooks").and_then(Value::as_object_mut) else {
        return false;
    };
    let mut changed = false;
    let mut emptied = Vec::new();
    for (event, groups) in hooks.iter_mut() {
        let Some(groups) = groups.as_array_mut() else {
            continue;
        };
        let mut removed = false;
        groups.retain_mut(|group| {
            let Some(handlers) = group.get_mut("hooks").and_then(Value::as_array_mut) else {
                return true;
            };
            let before = handlers.len();
            handlers.retain(|handler| !is_ours(handler));
            removed |= handlers.len() != before;
            // Groups that only held rice's hooks go; others keep their remaining hooks.
            !(handlers.is_empty() && before > 0)
        });
        changed |= removed;
        // Only lists that rice emptied go; a list the user left empty stays.
        if removed && groups.is_empty() {
            emptied.push(event.clone());
        }
    }
    for event in &emptied {
        hooks.remove(event);
    }
    if !emptied.is_empty()
        && hooks.is_empty()
        && let Some(root) = settings.as_object_mut()
    {
        root.remove("hooks");
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_tool_calls() {
        assert_eq!(describe("Bash", &json!({ "command": " npm test " })), (ToolKind::Command, "npm test".into()));
        assert_eq!(describe("Edit", &json!({ "file_path": r"C:\x\a.rs" })), (ToolKind::Edit, r"C:\x\a.rs".into()));
        assert_eq!(describe("WebFetch", &json!({ "url": "https://x.dev" })), (ToolKind::Fetch, "https://x.dev".into()));
        assert_eq!(describe("mcp__github__create_issue", &json!({})), (ToolKind::Mcp, "github · create_issue".into()));
        assert_eq!(describe("Task", &json!({ "a": 1 })), (ToolKind::Other, r#"Task {"a":1}"#.into()));
        let (_, long) = describe("Bash", &json!({ "command": "x".repeat(700) }));
        assert_eq!(long.chars().count(), DETAIL_MAX + 1);
        assert_eq!(summary(&json!({ "command": "ls", "description": " List files " })), Some("List files".into()));
        assert_eq!(summary(&json!({ "command": "ls", "description": "" })), None);
        assert_eq!(summary(&json!({ "file_path": "a.rs" })), None);
        assert_eq!(project_name(r"C:\Users\joni\Projekte\rice\"), "rice");
        assert_eq!(project_name("/home/joni/rice"), "rice");
    }

    #[test]
    fn reads_claude_payloads() {
        let permission = json!({
            "session_id": "s1", "cwd": r"C:\rice", "hook_event_name": "PermissionRequest",
            "tool_name": "Bash", "tool_input": { "command": "ls" }, "permission_mode": "default"
        });
        assert_eq!(
            claude_message(&permission),
            Some(PipeMessage::Permission {
                v: PROTOCOL, agent: "claude".into(), session: "s1".into(), subagent: None, cwd: r"C:\rice".into(),
                tool: "Bash".into(), input: json!({ "command": "ls" }),
            })
        );
        let batch = json!({
            "hook_event_name": "PostToolBatch", "session_id": "s1", "cwd": r"C:\rice", "agent_id": "a7",
            "tool_calls": [
                { "tool_name": "Bash", "tool_input": { "command": " ls " }, "tool_use_id": "t1", "tool_response": "x" },
                { "tool_name": "Edit", "tool_input": { "file_path": "a.rs" }, "tool_use_id": "t2" },
                { "tool_input": {} }
            ]
        });
        assert_eq!(
            claude_message(&batch),
            Some(PipeMessage::Settled {
                v: PROTOCOL, agent: "claude".into(), session: "s1".into(), subagent: Some("a7".into()),
                calls: vec![Call { tool: "Bash".into(), detail: "ls".into() }, Call { tool: "Edit".into(), detail: "a.rs".into() }],
            })
        );
        // Older messages without `subagent` still parse.
        let old: PipeMessage = serde_json::from_str(
            r#"{"type":"permission","v":1,"agent":"claude","session":"s","cwd":"","tool":"Bash","input":{}}"#,
        )
        .unwrap();
        assert!(matches!(old, PipeMessage::Permission { subagent: None, .. }));
        let stop = json!({ "hook_event_name": "Stop", "session_id": "s1", "cwd": "C:\\rice", "last_assistant_message": "Fertig." });
        assert!(matches!(claude_message(&stop), Some(PipeMessage::Status { state: AgentStatusState::Done, message: Some(m), .. }) if m == "Fertig."));
        let idle = json!({ "hook_event_name": "Notification", "notification_type": "idle_prompt", "message": "waiting" });
        assert!(matches!(claude_message(&idle), Some(PipeMessage::Status { state: AgentStatusState::Waiting, .. })));
        assert_eq!(claude_message(&json!({ "hook_event_name": "Notification", "notification_type": "permission_prompt" })), None);
        assert_eq!(claude_message(&json!({ "hook_event_name": "PreToolUse" })), None);
    }

    #[test]
    fn describes_opencode_and_pi_calls() {
        assert_eq!(describe("shell", &json!({ "command": "git status" })), (ToolKind::Command, "git status".into()));
        assert_eq!(describe("shell", &json!({ "resources": ["git add .", "git commit"] })), (ToolKind::Command, "git add . · git commit".into()));
        assert_eq!(describe("edit", &json!({ "path": r"C:\x\a.rs" })), (ToolKind::Edit, r"C:\x\a.rs".into()));
        assert_eq!(describe("write", &json!({ "path": "b.ts", "content": "x" })), (ToolKind::Write, "b.ts".into()));
        assert_eq!(describe("powershell", &json!({ "command": "dir" })), (ToolKind::Command, "dir".into()));
        assert_eq!(describe("webfetch", &json!({ "url": "https://x.dev" })), (ToolKind::Fetch, "https://x.dev".into()));
    }

    #[test]
    fn reads_plugin_messages() {
        let ask = json!({ "event": "permission", "session": "ses_1", "cwd": r"C:\rice", "tool": "bash", "input": { "command": "ls" } });
        assert_eq!(
            plugin_message("pi", &ask),
            Some(PipeMessage::Permission {
                v: PROTOCOL, agent: "pi".into(), session: "ses_1".into(), subagent: None, cwd: r"C:\rice".into(),
                tool: "bash".into(), input: json!({ "command": "ls" }),
            })
        );
        let done = json!({ "event": "status", "session": "s", "cwd": "", "state": "done" });
        assert!(matches!(plugin_message("opencode", &done), Some(PipeMessage::Status { state: AgentStatusState::Done, message: None, .. })));
        assert_eq!(plugin_message("pi", &json!({ "event": "status", "state": "busy" })), None);
        assert_eq!(plugin_message("pi", &json!({ "event": "permission", "tool": "" })), None);
        assert_eq!(plugin_message("pi", &json!({ "hook_event_name": "Stop" })), None);
        assert_eq!(plugin_answer(Decision::Allow), "allow");
        assert_eq!(plugin_answer(Decision::Deny), "deny");
        assert_eq!(plugin_answer(Decision::Terminal), "terminal");
    }

    #[test]
    fn writes_plugins_that_start_this_rice() {
        let exe = r"C:\Program Files\rice\rice.exe";
        for text in [opencode_plugin(exe), pi_extension(exe)] {
            assert!(is_rice_plugin(&text));
            assert!(!text.contains("__RICE_EXE__"));
            assert!(text.contains(r#""C:\\Program Files\\rice\\rice.exe""#), "{text}");
        }
        assert!(opencode_plugin(exe).contains(r#"["--agent-hook", "opencode"]"#));
        assert!(pi_extension(exe).contains(r#"["--agent-hook", "pi"]"#));
        assert!(!is_rice_plugin("export default {}"));
    }

    #[test]
    fn answers_claude() {
        let allow = claude_answer(Decision::Allow).unwrap();
        assert_eq!(allow["hookSpecificOutput"]["hookEventName"], "PermissionRequest");
        assert_eq!(allow["hookSpecificOutput"]["decision"]["behavior"], "allow");
        assert_eq!(claude_answer(Decision::Deny).unwrap()["hookSpecificOutput"]["decision"]["behavior"], "deny");
        assert_eq!(claude_answer(Decision::Terminal), None);
        let message: PipeMessage = serde_json::from_str(
            r#"{"type":"status","v":1,"agent":"claude","session":"","cwd":"","state":"waiting","message":null}"#,
        )
        .unwrap();
        assert!(matches!(message, PipeMessage::Status { .. }));
        assert_eq!(serde_json::to_string(&PipeAnswer { decision: Decision::Terminal }).unwrap(), r#"{"decision":"terminal"}"#);
    }

    #[test]
    fn edits_claude_settings_around_existing_hooks() {
        let original = json!({
            "model": "opus",
            "hooks": { "SessionStart": [{ "hooks": [{ "type": "command", "command": "echo hi" }] }] }
        });
        let mut settings = original.clone();
        assert!(!claude_connected(&settings));
        claude_connect(&mut settings, r"C:\rice\rice.exe").unwrap();
        assert!(claude_connected(&settings));
        let permission = &settings["hooks"]["PermissionRequest"][0];
        assert_eq!(permission["matcher"], "*");
        assert_eq!(permission["hooks"][0]["args"], json!(["--agent-hook", "claude"]));
        assert_eq!(permission["hooks"][0]["command"], r"C:\rice\rice.exe");
        assert_eq!(permission["hooks"][0].get("async"), None);
        assert_eq!(settings["hooks"]["Stop"][0].get("matcher"), None);
        assert_eq!(settings["hooks"]["PostToolBatch"][0]["hooks"][0]["async"], true);
        assert!(!claude_outdated(&settings, r"C:\rice\rice.exe"));
        // Connecting again (e.g. from a new install path) replaces, never duplicates.
        claude_connect(&mut settings, r"D:\rice.exe").unwrap();
        assert_eq!(settings["hooks"]["PermissionRequest"].as_array().unwrap().len(), 1);
        assert!(claude_disconnect(&mut settings));
        assert_eq!(settings, original);
        assert!(!claude_disconnect(&mut settings));

        // A user hook in the same group survives; the empty hooks object goes.
        let mut shared = json!({ "hooks": {} });
        claude_connect(&mut shared, "rice.exe").unwrap();
        shared["hooks"]["Stop"][0]["hooks"].as_array_mut().unwrap().push(json!({ "type": "command", "command": "beep" }));
        claude_disconnect(&mut shared);
        assert_eq!(shared, json!({ "hooks": { "Stop": [{ "hooks": [{ "type": "command", "command": "beep" }] }] } }));
        let mut empty = json!({});
        claude_connect(&mut empty, "rice.exe").unwrap();
        claude_disconnect(&mut empty);
        assert_eq!(empty, json!({}));

        assert!(claude_connect(&mut json!([1, 2]), "rice.exe").is_err());
        assert!(claude_connect(&mut json!({ "hooks": [] }), "rice.exe").is_err());
    }

    #[test]
    fn notices_hooks_of_an_older_rice() {
        let exe = r"C:\rice\rice.exe";
        let mut settings = json!({});
        claude_connect(&mut settings, exe).unwrap();
        // Hooks of the first version: no PostToolBatch, nothing async.
        let mut old = settings.clone();
        old["hooks"].as_object_mut().unwrap().remove("PostToolBatch");
        old["hooks"]["Stop"][0]["hooks"][0].as_object_mut().unwrap().remove("async");
        assert!(claude_outdated(&old, exe));
        // Another install keeps its hooks; nothing connected is nothing to update.
        assert!(!claude_outdated(&old, r"D:\other\rice.exe"));
        assert!(!claude_outdated(&json!({ "model": "opus" }), exe));
        // A user's hook added to rice's group does not count as rice's.
        let mut shared = settings.clone();
        shared["hooks"]["Stop"][0]["hooks"].as_array_mut().unwrap().push(json!({ "type": "command", "command": "beep" }));
        assert!(!claude_outdated(&shared, exe));
    }
}
