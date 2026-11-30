#[derive(Debug)]
pub enum ProcessError {
    NoSuchProcess,
    PermissionDenied,
    InvalidOperation,
}

pub fn send_signal(pid: i32, signal: i32) -> Result<(), ProcessError> { todo!() }