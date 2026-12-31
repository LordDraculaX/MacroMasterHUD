//! Single-instance flock so two HUD windows never fight over global input.

use crate::config;
use std::fs::OpenOptions;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::path::PathBuf;

pub struct InstanceLock {
    file: std::fs::File,
    path: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum LockError {
    #[error("another Macro Master HUD instance is already running")]
    AlreadyRunning,
    #[error("cannot create instance lock: {0}")]
    Io(#[from] std::io::Error),
}

impl InstanceLock {
    pub fn acquire() -> Result<Self, LockError> {
        let dir = config::config_dir();
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(".instance.lock");
        let mut file = OpenOptions::new().create(true).read(true).write(true).open(&path)?;
        let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        if rc != 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::WouldBlock
                || err.raw_os_error() == Some(libc::EWOULDBLOCK)
            {
                return Err(LockError::AlreadyRunning);
            }
            return Err(LockError::Io(err));
        }
        file.set_len(0)?;
        let _ = writeln!(file, "{}", std::process::id());
        let _ = file.flush();
        Ok(Self { file, path })
    }
}

impl Drop for InstanceLock {
    fn drop(&mut self) {
        unsafe {
            let _ = libc::flock(self.file.as_raw_fd(), libc::LOCK_UN);
        }
        let _ = std::fs::remove_file(&self.path);
    }
}
