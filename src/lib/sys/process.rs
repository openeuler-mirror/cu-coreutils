#[derive(Debug)]
pub enum ProcessError {
    NoSuchProcess,
    PermissionDenied,
    InvalidOperation,
}

pub fn send_signal(pid: i32, signal: i32) -> Result<(), ProcessError> {
    #[cfg(unix)] {
        match unsafe { libc::kill(pid, signal) } {
            0 => Ok(()),
            _ => match std::io::Error::last_os_error().raw_os_error() {
                Some(libc::ESRCH) => Err(ProcessError::NoSuchProcess),
                Some(libc::EPERM) => Err(ProcessError::PermissionDenied),
                _ => Err(ProcessError::InvalidOperation),
            },
        }
    }
}