//! Client of the Emberwick Runtime, a local AI runtime of a separate project
//! (<https://github.com/johnnyjack123/emberwick>, `docs/runtime-api.md`): JSON-RPC 2.0
//! over the user's named pipe, one message per line. rice uses its semantic search.
//!
//! The runtime starts on demand and exits about 10 s after its last client, so a
//! connection per request costs nothing while rice is idle.

use serde_json::{Value, json};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::{ConvertSidToStringSidW, GetSecurityInfo, SE_KERNEL_OBJECT};
use windows::Win32::Security::{OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID};
use windows::Win32::System::Pipes::{GetNamedPipeServerProcessId, PeekNamedPipe, WaitNamedPipeW};
use windows::Win32::System::Registry::KEY_READ;
use windows::Win32::System::Threading::{
    CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW, CreateProcessW, PROCESS_CREATION_FLAGS, PROCESS_INFORMATION, STARTUPINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;
use windows::core::{HSTRING, PCWSTR, PWSTR};

/// Where the Emberwick installer records the runtime (`Path`, `Pipe`).
const REGISTRY_KEY: &str = r"Software\Emberwick\Runtime";
/// Protocol version rice speaks (`runtime.hello`).
const PROTOCOL: u64 = 1;
/// Name rice introduces itself with; folder approvals belong to this name plus
/// the folder of rice.exe.
const CLIENT_NAME: &str = "rice";
/// A cold start answers within ~30 ms; this leaves room for a busy machine and
/// for an exiting runtime to hand over.
const START_TIMEOUT: Duration = Duration::from_secs(8);
const POLL: Duration = Duration::from_millis(10);
/// Longest line rice accepts; search results are a few kilobytes.
const MAX_LINE: usize = 8 * 1024 * 1024;
const ERROR_FILE_NOT_FOUND: i32 = 2;
const ERROR_PIPE_BUSY: i32 = 231;
/// `SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION`: whoever owns the pipe may
/// learn who rice is, but cannot act as rice.
const SECURITY_IDENTIFICATION: u32 = 0x0001_0000;

/// Why a call failed.
#[derive(Debug)]
pub enum Error {
    /// Emberwick is not installed (no registry entry or no program).
    NotInstalled,
    /// The runtime did not come up in time.
    NotRunning,
    /// Another user's program holds the pipe name; rice does not talk to it.
    Foreign,
    /// No answer within the call's time limit.
    Timeout,
    /// The runtime answered with a JSON-RPC error (`code` as in the protocol).
    Rpc { code: i64, message: String },
    /// Anything else: pipe errors, malformed answers.
    Other(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotInstalled => f.write_str("Emberwick is not installed"),
            Error::NotRunning => f.write_str("the Emberwick runtime did not start"),
            Error::Foreign => f.write_str("another program holds the Emberwick pipe name"),
            Error::Timeout => f.write_str("the Emberwick runtime did not answer in time"),
            Error::Rpc { code, message } => write!(f, "{message} (code {code})"),
            Error::Other(detail) => f.write_str(detail),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Error::Other(error.to_string())
    }
}

/// The installed runtime: its program and its pipe.
struct Install {
    exe: PathBuf,
    pipe: String,
}

fn install() -> Option<Install> {
    let key = crate::registry::Key::open(REGISTRY_KEY, KEY_READ)?;
    let exe = PathBuf::from(key.string("Path")?.trim().trim_matches('"'));
    let pipe = key.string("Pipe")?.trim().to_owned();
    (exe.is_file() && pipe.starts_with(r"\\.\pipe\")).then_some(Install { exe, pipe })
}

/// Whether Emberwick is installed, without starting anything.
pub fn installed() -> bool {
    install().is_some()
}

/// An open, introduced connection to the runtime.
pub struct Client {
    pipe: File,
    pending: Vec<u8>,
    next_id: u64,
}

impl Client {
    /// Connects to the user's runtime, starting it if needed, and introduces rice.
    pub fn connect() -> Result<Client, Error> {
        let install = install().ok_or(Error::NotInstalled)?;
        let pipe = open_pipe(&install)?;
        check_owner(&pipe)?;
        let mut client = Client { pipe, pending: Vec::new(), next_id: 1 };
        client.call(
            "runtime.hello",
            json!({ "client": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION"), "protocol": PROTOCOL }),
            Duration::from_secs(5),
        )?;
        Ok(client)
    }

    /// Calls `method` and waits up to `timeout` for its result; notifications
    /// that arrive meanwhile are dropped.
    pub fn call(&mut self, method: &str, params: Value, timeout: Duration) -> Result<Value, Error> {
        let id = self.next_id;
        self.next_id += 1;
        let mut line = serde_json::to_vec(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))
            .map_err(|error| Error::Other(error.to_string()))?;
        line.push(b'\n');
        self.pipe.write_all(&line)?;
        let deadline = Instant::now() + timeout;
        loop {
            let message = self.next_message(deadline)?;
            if message.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if let Some(error) = message.get("error") {
                return Err(Error::Rpc {
                    code: error["code"].as_i64().unwrap_or(0),
                    message: error["message"].as_str().unwrap_or_default().to_owned(),
                });
            }
            return Ok(message.get("result").cloned().unwrap_or(Value::Null));
        }
    }

    /// Lets the runtime (and the consent dialog it opens) take the foreground;
    /// only works while rice itself is in front.
    pub fn allow_foreground(&self) {
        let mut pid = 0u32;
        // SAFETY: the pipe stays open for both calls; out-pointer to a local.
        unsafe {
            if GetNamedPipeServerProcessId(HANDLE(self.pipe.as_raw_handle()), &mut pid).is_ok() && pid != 0 {
                let _ = AllowSetForegroundWindow(pid);
            }
        }
    }

    fn next_message(&mut self, deadline: Instant) -> Result<Value, Error> {
        loop {
            if let Some(end) = self.pending.iter().position(|&b| b == b'\n') {
                let line: Vec<u8> = self.pending.drain(..=end).collect();
                let line = line.trim_ascii();
                if line.is_empty() {
                    continue;
                }
                return serde_json::from_slice(line).map_err(|error| Error::Other(format!("not JSON: {error}")));
            }
            if self.pending.len() > MAX_LINE {
                return Err(Error::Other("answer too long".to_owned()));
            }
            let available = self.available()?;
            if available == 0 {
                if Instant::now() >= deadline {
                    return Err(Error::Timeout);
                }
                std::thread::sleep(POLL);
                continue;
            }
            let mut buffer = vec![0u8; available.min(64 * 1024) as usize];
            let read = self.pipe.read(&mut buffer)?;
            if read == 0 {
                return Err(Error::Other("the runtime hung up".to_owned()));
            }
            self.pending.extend_from_slice(&buffer[..read]);
        }
    }

    /// Bytes waiting in the pipe, so a read never blocks past the deadline.
    fn available(&self) -> Result<u32, Error> {
        let mut available = 0u32;
        // SAFETY: the pipe is open; only the byte count is requested.
        unsafe { PeekNamedPipe(HANDLE(self.pipe.as_raw_handle()), None, 0, None, Some(&mut available), None) }
            .map_err(|_| Error::Other("the runtime hung up".to_owned()))?;
        Ok(available)
    }
}

/// Opens the pipe; while it is missing, starts the runtime (again after a few
/// seconds, in case the first start met an exiting instance).
fn open_pipe(install: &Install) -> Result<File, Error> {
    let deadline = Instant::now() + START_TIMEOUT;
    let mut started: Option<Instant> = None;
    loop {
        let opened = OpenOptions::new().read(true).write(true).security_qos_flags(SECURITY_IDENTIFICATION).open(&install.pipe);
        let left = deadline.saturating_duration_since(Instant::now());
        match opened {
            Ok(file) => return Ok(file),
            Err(error) if error.raw_os_error() == Some(ERROR_FILE_NOT_FOUND) => {
                if started.is_none_or(|at| at.elapsed() >= Duration::from_secs(4)) {
                    start_runtime(&install.exe)?;
                    started = Some(Instant::now());
                }
                if left.is_zero() {
                    return Err(Error::NotRunning);
                }
                std::thread::sleep(Duration::from_millis(25).min(left));
            }
            Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY) => {
                if left.is_zero() {
                    return Err(Error::Timeout);
                }
                let millis = u32::try_from(left.as_millis()).unwrap_or(u32::MAX).max(1);
                // SAFETY: NUL-terminated pipe name; returns when an instance is free or the pipe vanished.
                let _ = unsafe { WaitNamedPipeW(&HSTRING::from(install.pipe.as_str()), millis) };
            }
            Err(error) => return Err(error.into()),
        }
    }
}

/// Refuses a pipe that this user does not own: the runtime names the user as
/// owner, which only the user or an administrator can do. The name protects
/// nothing, anyone can compute it.
fn check_owner(pipe: &File) -> Result<(), Error> {
    let me = crate::pipes::current_user_sid().map_err(|error| Error::Other(error.to_string()))?;
    let mut owner = PSID::default();
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: the pipe is open; the descriptor (which holds `owner`) is freed below.
    let owner = unsafe {
        let status = GetSecurityInfo(
            HANDLE(pipe.as_raw_handle()),
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            Some(&mut owner),
            None,
            None,
            None,
            Some(&mut descriptor),
        );
        let text = if status.is_ok() { sid_text(owner) } else { None };
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        text
    };
    match owner {
        Some(owner) if owner.eq_ignore_ascii_case(&me) => Ok(()),
        Some(owner) => {
            log::warn!("emberwick: the pipe belongs to {owner}, not to this user; not connecting");
            Err(Error::Foreign)
        }
        None => Err(Error::Other("cannot read the owner of the Emberwick pipe".to_owned())),
    }
}

fn sid_text(sid: PSID) -> Option<String> {
    let mut text = PWSTR::null();
    // SAFETY: a valid SID from GetSecurityInfo; the string is freed below.
    unsafe {
        ConvertSidToStringSidW(sid, &mut text).ok()?;
        let result = text.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(text.0.cast())));
        result
    }
}

/// Starts `<exe> --runtime` without a window, without waiting and without
/// passing on handles, outside rice's job object where allowed.
fn start_runtime(exe: &Path) -> Result<(), Error> {
    spawn(exe, CREATE_BREAKAWAY_FROM_JOB)
        .or_else(|_| spawn(exe, PROCESS_CREATION_FLAGS(0)))
        .map_err(|error| Error::Other(format!("cannot start {}: {error}", exe.display())))?;
    log::info!("emberwick: started the runtime");
    Ok(())
}

fn spawn(exe: &Path, flags: PROCESS_CREATION_FLAGS) -> windows::core::Result<()> {
    let application = HSTRING::from(exe.as_os_str());
    let mut line: Vec<u16> = format!("\"{}\" --runtime", exe.display()).encode_utf16().chain([0]).collect();
    // Its own folder, so the runtime does not keep rice's working folder in use.
    let folder = exe.parent().map(|dir| HSTRING::from(dir.as_os_str()));
    let startup = STARTUPINFOW { cb: std::mem::size_of::<STARTUPINFOW>() as u32, ..Default::default() };
    let mut info = PROCESS_INFORMATION::default();
    // SAFETY: valid strings and a writable command line that outlive the call;
    // the returned handles are closed right away.
    unsafe {
        CreateProcessW(
            &application,
            Some(PWSTR(line.as_mut_ptr())),
            None,
            None,
            false,
            flags | CREATE_NO_WINDOW,
            None,
            folder.as_ref().map_or(PCWSTR::null(), |dir| PCWSTR(dir.as_ptr())),
            &startup,
            &mut info,
        )?;
        let _ = CloseHandle(info.hThread);
        let _ = CloseHandle(info.hProcess);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Talks to the installed runtime (starts it if needed); run by hand with
    /// `cargo test -p rice-win emberwick -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs an installed Emberwick"]
    fn talks_to_the_installed_runtime() {
        let started = Instant::now();
        let mut client = Client::connect().expect("connect");
        println!("connected in {:?}", started.elapsed());
        let status = client.call("runtime.status", json!({}), Duration::from_secs(5)).expect("status");
        println!("runtime {} protocol {}", status["version"], status["protocol"]);
        for (id, module) in status["modules"].as_object().into_iter().flatten() {
            println!("  {id}: {}", module["state"]);
        }
        let list = client.call("index.list", json!({}), Duration::from_secs(5)).expect("index.list");
        println!("folders for rice: {}", list["indexes"].as_array().map_or(0, Vec::len));
        let search = client.call("index.search", json!({ "query": "test", "k": 3 }), Duration::from_secs(10));
        println!("search without folders: {search:?}");
    }
}
