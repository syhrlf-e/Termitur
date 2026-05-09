use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Mutex;
use thiserror::Error;

use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};

use crate::config::schema::Shell;

#[derive(Debug, Error)]
#[allow(clippy::enum_variant_names)]
pub enum SessionError {
    #[error("PTY Error: {0}")]
    PtyError(String),

    #[error("IO Error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Lock Error: {0}")]
    LockError(String),
}

pub struct PtySession {
    master: Box<dyn MasterPty + Send>,
    child: Box<dyn Child + Send + Sync>,
    reader: Mutex<Box<dyn Read + Send>>,
    writer: Mutex<Box<dyn Write + Send>>,
}

fn shell_to_command(shell: Shell) -> String {
    match shell {
        Shell::Bash => "bash".to_string(),
        Shell::Zsh => "zsh".to_string(),
        Shell::PowerShell => if cfg!(target_os = "windows") {
            "powershell.exe".to_string()
        } else {
            "pwsh".to_string()
        },
        Shell::Fish => "fish".to_string(),
    }
}

pub fn spawn_shell(shell: Shell, path: PathBuf) -> Result<PtySession, SessionError> {
    let pty_system = native_pty_system();
    
    let pair = pty_system.openpty(PtySize {
        rows: 24,
        cols: 80,
        pixel_width: 0,
        pixel_height: 0,
    }).map_err(|e| {
        tracing::error!("Failed to open PTY: {}", e);
        SessionError::PtyError(e.to_string())
    })?;

    let cmd_str = shell_to_command(shell);
    tracing::info!("Spawning shell: {} at {}", cmd_str, path.display());
    
    let mut cmd = CommandBuilder::new(&cmd_str);
    cmd.cwd(path);

    let child = pair.slave.spawn_command(cmd).map_err(|e| {
        tracing::error!("Failed to spawn shell '{}': {}", cmd_str, e);
        SessionError::PtyError(e.to_string())
    })?;
    let reader = pair.master.try_clone_reader().map_err(|e| SessionError::PtyError(e.to_string()))?;
    let writer = pair.master.take_writer().map_err(|e| SessionError::PtyError(e.to_string()))?;

    tracing::info!("Successfully spawned shell: {}", cmd_str);

    Ok(PtySession {
        master: pair.master,
        child,
        reader: Mutex::new(reader),
        writer: Mutex::new(writer),
    })
}

pub fn write_to_shell(session: &PtySession, input: &str) -> Result<(), SessionError> {
    let mut writer = session.writer.lock().map_err(|_| SessionError::LockError("Failed to lock writer".to_string()))?;
    writer.write_all(input.as_bytes())?;
    writer.flush()?;
    Ok(())
}

pub fn read_from_shell(session: &PtySession) -> Result<String, SessionError> {
    let mut reader = session.reader.lock().map_err(|_| SessionError::LockError("Failed to lock reader".to_string()))?;
    let mut buf = [0u8; 1024];
    
    let n = reader.read(&mut buf)?;
    Ok(String::from_utf8_lossy(&buf[..n]).into_owned())
}

pub fn resize_pty(session: &PtySession, cols: u16, rows: u16) -> Result<(), SessionError> {
    session.master.resize(PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    }).map_err(|e| SessionError::PtyError(e.to_string()))
}

pub fn kill_session(mut session: PtySession) -> Result<(), SessionError> {
    session.child.kill().map_err(|e| SessionError::PtyError(e.to_string()))?;
    session.child.wait().map_err(|e| SessionError::PtyError(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_spawn_and_io() {
        let shell = if cfg!(target_os = "windows") { Shell::PowerShell } else { Shell::Bash };
        let path = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let session = spawn_shell(shell, path);

        if let Ok(session) = session {
            let cmd = if cfg!(target_os = "windows") { "\r\n" } else { "\n" };
            let write_res = write_to_shell(&session, cmd);
            assert!(write_res.is_ok(), "Failed to write to shell");

            let kill_res = kill_session(session);
            assert!(kill_res.is_ok(), "Failed to kill session");
        }
    }
}
