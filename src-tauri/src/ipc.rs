//! Named pipes between the running rice and its helper processes
//! (`rice.exe --agent-hook`, `rice.exe --action`): only this user can open
//! them, and a helper talks only to the very same rice.exe.

use rice_win::pipes::UserOnly;
use std::fs::{File, OpenOptions};
use std::future::Future;
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::time::Duration;
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

/// `SECURITY_IDENTIFICATION`: the server may learn who calls, not act as the caller.
const SECURITY_IDENTIFICATION: u32 = 0x0001_0000;
/// All pipe instances are busy for a moment.
const ERROR_PIPE_BUSY: i32 = 231;

/// Serves the pipe `name` until an error stops it; every client runs
/// `converse` in a task of its own. `label` names the pipe in the log.
pub async fn serve<F, Fut>(name: &str, label: &'static str, mut converse: F) -> io::Result<()>
where
    F: FnMut(NamedPipeServer) -> Fut + Send,
    Fut: Future<Output = io::Result<()>> + Send + 'static,
{
    let mut security = UserOnly::new().map_err(io::Error::other)?;
    // The first instance fails if another program already holds the name.
    let mut server = create(name, &mut security, true)?;
    loop {
        if let Err(error) = server.connect().await {
            // E.g. a client that left before we accepted it.
            log::debug!("{label}: connect failed ({error})");
            server = create(name, &mut security, false)?;
            continue;
        }
        let client = std::mem::replace(&mut server, create(name, &mut security, false)?);
        let conversation = converse(client);
        tauri::async_runtime::spawn(async move {
            if let Err(error) = conversation.await {
                log::debug!("{label}: {error}");
            }
        });
    }
}

/// One instance of the pipe `name`; `first` claims the name.
pub fn create(name: &str, security: &mut UserOnly, first: bool) -> io::Result<NamedPipeServer> {
    let mut options = ServerOptions::new();
    options.first_pipe_instance(first).reject_remote_clients(true);
    // SAFETY: `security` outlives the call; the system copies the descriptor.
    unsafe { options.create_with_security_attributes_raw(name, security.as_mut_ptr()) }
}

/// The pipe `name` of the running rice, if it is this very program.
pub fn connect(name: &str) -> Option<File> {
    for _ in 0..40 {
        match OpenOptions::new().read(true).write(true).security_qos_flags(SECURITY_IDENTIFICATION).open(name) {
            Ok(pipe) => return is_rice(&pipe).then_some(pipe),
            Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY) => std::thread::sleep(Duration::from_millis(50)),
            // Not found: rice is not running.
            Err(_) => return None,
        }
    }
    None
}

/// Tool inputs can contain secrets: only the same rice.exe may read them,
/// not a program that took the pipe's name first.
fn is_rice(pipe: &File) -> bool {
    match (rice_win::pipes::server_executable(pipe), std::env::current_exe()) {
        (Some(server), Ok(own)) => same_file(&server, &own),
        _ => false,
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    let normal = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_owned()).to_string_lossy().to_lowercase();
    normal(a) == normal(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_paths_like_windows() {
        let own = std::env::current_exe().unwrap();
        let upper = std::path::PathBuf::from(own.to_string_lossy().to_uppercase());
        assert!(same_file(&own, &upper));
        assert!(!same_file(&own, &own.with_file_name("other.exe")));
    }
}
