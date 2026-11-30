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
fn parse_utmp_entry(buf: &[u8]) -> Result<LoginSession, UtmpError> {
    // 调整时间戳的字节偏移量
    let record_type = NativeEndian::read_i32(&buf[0..4]);
    let pid = NativeEndian::read_i32(&buf[4..8]);
    let line_start = 8;
    let line_end = line_start + 32; // 设备名通常最多32字节
    let line = parse_c_string(&buf[line_start..line_end])?;
    
    let id_start = line_end;
    let id_end = id_start + 4; // 某些系统有id字段
    
    let user_start = id_end;
    let user_end = user_start + 32; // 用户名通常最多32字节
    let user = parse_c_string(&buf[user_start..user_end])?;
    
    let host_start = user_end;
    let host_end = host_start + 256; // 主机名可能较长
    let host = parse_c_string(&buf[host_start..host_end])?;
    
    let exit_status_start = host_end;
    let exit_e = NativeEndian::read_i16(&buf[exit_status_start..exit_status_start + 2]);
    let exit_s = NativeEndian::read_i16(&buf[exit_status_start + 2..exit_status_start + 4]);
    
    //let tv_sec = NativeEndian::read_i32(&buf[exit_status_start + 4..exit_status_start + 8]) as i64;

    // 调整时间戳的位置，可能需要根据系统调整偏移量
    #[cfg(target_os = "linux")]
    let time_offset = 336; // Linux下时间戳的偏移量
    
    #[cfg(target_os = "macos")]
    let time_offset = 328; // macOS下时间戳的偏移量
    
    let tv_sec = NativeEndian::read_i32(&buf[time_offset..time_offset+4]) as i64;
    
    Ok(LoginSession {
        username: user,
        tty_device: line,
        hostname: if host.is_empty() { None } else { Some(host) },
        session_pid: pid,
        session_type: UtmpType::from(record_type),
        login_time: tv_sec,
        exit_status: if exit_e != 0 || exit_s != 0 {
            Some((exit_e as i32, exit_s as i32))
        } else {
            None
        },
    })
}



/// 从文件中查找启动时间记录
fn find_boot_time_in_file(path: &str) -> Result<Option<i64>, UtmpError> {
    let path = Path::new(path);
    if !path.exists() {
        return Ok(None);
    }
    
    let mut file = File::open(path)?;
    let mut boot_time = None;
    
    while let Some(entry) = read_utmp_entry(&mut file)? {
        if entry.session_type == UtmpType::BootTime {
            boot_time = Some(entry.login_time);
            break;
        }
    }
    
    Ok(boot_time)
}

/// 解析 C 风格字符串 (以 null 结尾)
fn parse_c_string(bytes: &[u8]) -> Result<String, UtmpError> {
    let nul_pos = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    let str_bytes = &bytes[..nul_pos];
    
    std::str::from_utf8(str_bytes)
        .map(|s| s.trim().to_string())
        .map_err(|_| UtmpError::InvalidUtf8Conversion)
}