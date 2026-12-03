//! Process-level helpers: single-instance lock and termination signals.
#![allow(unsafe_code)]

use std::fs::File;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::sync::mpsc;

use crate::controller::Msg;

/// An exclusive `flock` held for the daemon's lifetime.
#[derive(Debug)]
pub struct InstanceLock {
    _file: File,
}

impl InstanceLock {
    /// Returns `Ok(None)` if another daemon holds the lock.
    pub fn acquire(path: &Path) -> std::io::Result<Option<Self>> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)?;
        // SAFETY: flock on a valid open file descriptor.
        let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        if rc == 0 {
            use std::io::Write;
            let mut f = &file;
            let _ = file.set_len(0);
            let _ = writeln!(f, "{}", std::process::id());
            return Ok(Some(Self { _file: file }));
        }
        let err = std::io::Error::last_os_error();
        if err.raw_os_error() == Some(libc::EWOULDBLOCK) {
            Ok(None)
        } else {
            Err(err)
        }
    }
}

fn termination_set() -> libc::sigset_t {
    // SAFETY: sigset_t is plain data initialised by sigemptyset before use.
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGTERM);
        libc::sigaddset(&mut set, libc::SIGINT);
        libc::sigaddset(&mut set, libc::SIGHUP);
        set
    }
}

/// Blocks SIGTERM/SIGINT/SIGHUP in the calling thread and every thread spawned afterwards.
pub fn block_termination_signals() {
    let set = termination_set();
    // SAFETY: valid signal set; old mask not needed.
    unsafe {
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
    }
}

/// Waits for a termination signal and asks the controller to shut down.
pub fn spawn_signal_waiter(tx: mpsc::Sender<Msg>) {
    std::thread::Builder::new()
        .name("mico-signals".into())
        .spawn(move || {
            let set = termination_set();
            loop {
                let mut sig: libc::c_int = 0;
                // SAFETY: valid set and out-pointer; the signals are blocked in all threads.
                let rc = unsafe { libc::sigwait(&set, &mut sig) };
                if rc == 0 {
                    tracing::info!(signal = sig, "termination signal received");
                    let _ = tx.send(Msg::Shutdown);
                    return;
                }
            }
        })
        .expect("spawn signal thread");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_is_exclusive() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("l");
        let a = InstanceLock::acquire(&p).unwrap();
        assert!(a.is_some());
        // flock locks are per open file description: a second open conflicts
        assert!(InstanceLock::acquire(&p).unwrap().is_none());
        drop(a);
        assert!(InstanceLock::acquire(&p).unwrap().is_some());
    }
}
