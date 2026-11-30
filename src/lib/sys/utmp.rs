use std::error::Error;
use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use byteorder::{ByteOrder, NativeEndian};

// ========== 常量定义 ==========

/// 默认的 utmp 文件路径
pub const UTMP_FILE: &str = "/var/run/utmp";
/// 历史登录记录文件路径
pub const WTMP_FILE: &str = "/var/log/wtmp";
/// 当前登录记录文件路径 (某些系统)
pub const UTMPX_FILE: &str = "/var/run/utmpx";
/// 历史登录记录文件路径 (某些系统)
pub const WTMPX_FILE: &str = "/var/log/wtmpx";

/// utmp 记录大小 (Linux 通常为 384 字节)
const UTMP_RECORD_SIZE: usize = 384;
/// utmpx 记录大小 (macOS 通常为 372 字节)
// const UTMPX_RECORD_SIZE: usize = 372;

// ========== 错误类型 ==========

#[derive(Debug)]
pub enum UtmpError {
    IoError(std::io::Error),
    InvalidUtmpFile,
    UnsupportedPlatform,
    InvalidUtf8Conversion,
    InvalidEntry,
}

impl fmt::Display for UtmpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IoError(e) => write!(f, "I/O error: {}", e),
            Self::InvalidUtmpFile => write!(f, "Invalid utmp file format"),
            Self::UnsupportedPlatform => write!(f, "Unsupported platform"),
            Self::InvalidUtf8Conversion => write!(f, "Invalid UTF-8 sequence"),
            Self::InvalidEntry => write!(f, "Invalid utmp entry"),
        }
    }
}

impl Error for UtmpError {}

impl From<std::io::Error> for UtmpError {
    fn from(err: std::io::Error) -> Self {
        Self::IoError(err)
    }
}

// ========== 类型定义 ==========

/// utmp 记录类型 (兼容 Linux/macOS)
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UtmpType {
    Empty = 0,          // 空记录
    RunLevel = 1,       // 系统运行级别变化
    BootTime = 2,       // 系统启动时间
    NewTime = 3,        // 系统时间变化
    OldTime = 4,        // 系统时间变化前
    InitProcess = 5,    // 由 init 生成的进程
    LoginProcess = 6,   // 用户登录进程
    UserProcess = 7,    // 用户进程
    DeadProcess = 8,    // 已终止的进程
    Accounting = 9,     // 会计记录
    Unknown(i32),       // 未知类型
}

impl From<i32> for UtmpType {
    fn from(value: i32) -> Self {
        match value {
            0 => UtmpType::Empty,
            1 => UtmpType::RunLevel,
            2 => UtmpType::BootTime,
            3 => UtmpType::NewTime,
            4 => UtmpType::OldTime,
            5 => UtmpType::InitProcess,
            6 => UtmpType::LoginProcess,
            7 => UtmpType::UserProcess,
            8 => UtmpType::DeadProcess,
            9 => UtmpType::Accounting,
            _ => UtmpType::Unknown(value),
        }
    }
}

/// 登录会话信息
#[derive(Debug, Clone)]
pub struct LoginSession {
    pub username: String,
    pub tty_device: String,
    pub hostname: Option<String>,
    pub session_pid: i32,
    pub session_type: UtmpType,
    pub login_time: i64,
    pub exit_status: Option<(i32, i32)>,
}

// ========== 公共接口 ==========

/// 获取所有活跃会话 (UserProcess 类型)
pub fn get_active_sessions() -> Result<Vec<LoginSession>, UtmpError> {
    let mut sessions = Vec::new();
    let mut file = File::open(UTMP_FILE)?;
    
    while let Some(entry) = read_utmp_entry(&mut file)? {
        if entry.session_type == UtmpType::UserProcess {
            sessions.push(entry);
        }
    }
    
    Ok(sessions)
}

/// 获取系统启动时间 (从 utmp 或 wtmp)
pub fn get_system_boot_time() -> Result<i64, UtmpError> {
    // 先尝试从 utmp 查找
    if let Some(time) = find_boot_time_in_file(UTMP_FILE)? {
        return Ok(time);
    }
    
    // 如果 utmp 中没有，尝试从 wtmp 查找
    if let Some(time) = find_boot_time_in_file(WTMP_FILE)? {
        return Ok(time);
    }
    
    Err(UtmpError::InvalidEntry)
}

/// 读取单个 utmp 条目
pub fn read_utmp_entry(file: &mut File) -> Result<Option<LoginSession>, UtmpError> {
    let mut buf = [0u8; UTMP_RECORD_SIZE];
    
    match file.read_exact(&mut buf) {
        Ok(_) => parse_utmp_entry(&buf).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => Ok(None),
        Err(e) => Err(UtmpError::IoError(e)),
    }
}

// ========== 内部实现 ==========

/// 解析 utmp 条目 (兼容 Linux 和 macOS)
fn parse_utmp_entry(buf: &[u8]) -> Result<LoginSession, UtmpError> { todo!() }



/// 从文件中查找启动时间记录
fn find_boot_time_in_file(path: &str) -> Result<Option<i64>, UtmpError> { todo!() }

/// 解析 C 风格字符串 (以 null 结尾)
fn parse_c_string(bytes: &[u8]) -> Result<String, UtmpError> { todo!() }