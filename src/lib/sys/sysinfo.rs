use lazy_static::lazy_static;
use std::sync::RwLock;
use std::error::Error;
use std::fmt;
use std::net::IpAddr;
use std::ffi::CStr;
use libc;

// ========== 错误类型 ==========
#[derive(Debug)]
pub enum SysInfoError {
    ApiFailed(&'static str),
    InvalidUtf8Conversion,
    LockPoisoned,
}

impl fmt::Display for SysInfoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ApiFailed(name) => write!(f, "System call '{}' failed", name),
            Self::InvalidUtf8Conversion => write!(f, "Invalid UTF-8 sequence"),
            Self::LockPoisoned => write!(f, "Cache lock poisoned"),
        }
    }
}

impl Error for SysInfoError {}

// ========== 缓存结构 ==========
struct HostnameCache {
    full: Option<String>,
    short: Option<String>,
    domain: Option<String>,
    ips: Option<Vec<IpAddr>>,
}

lazy_static! {
    static ref CACHE: RwLock<HostnameCache> = RwLock::new(HostnameCache {
        full: None,
        short: None,
        domain: None,
        ips: None,
    });
}


// ========== 公共接口 ==========

/// 获取完整主机名 (hostname -f)
pub fn full_hostname() -> Result<String, SysInfoError> {
    let mut cache = CACHE.write().map_err(|_| SysInfoError::LockPoisoned)?;
    if let Some(name) = &cache.full {
        return Ok(name.clone());
    }

    let name = get_system_hostname()?;
    cache.full = Some(name.clone());
    Ok(name)
}

/// 获取短主机名 (hostname -s)
pub fn short_hostname() -> Result<String, SysInfoError> {
    let mut cache = CACHE.write().map_err(|_| SysInfoError::LockPoisoned)?;
    if let Some(name) = &cache.short {
        return Ok(name.clone());
    }

    let full = get_system_hostname()?;
    let short = full.split('.').next().unwrap_or(&full).to_string();
    cache.short = Some(short.clone());
    Ok(short)
}

/// 获取域名部分 (hostname -d)
pub fn domain_name() -> Result<Option<String>, SysInfoError> {
    let mut cache = CACHE.write().map_err(|_| SysInfoError::LockPoisoned)?;
    
    // 检查缓存时保持Option包装
    if cache.domain.is_some() {
        return Ok(cache.domain.clone());
    }

    let full = get_system_hostname()?;
    let domain = full.split_once('.').map(|(_, d)| d.to_string());
    cache.domain = domain.clone();
    Ok(domain)
}

/// 获取IP地址 (hostname -i)
pub fn ip_addresses() -> Result<Vec<IpAddr>, SysInfoError> {
    let mut cache = CACHE.write().map_err(|_| SysInfoError::LockPoisoned)?;
    if let Some(ips) = &cache.ips {
        return Ok(ips.clone());
    }

    let ips = get_system_ips()?;
    cache.ips = Some(ips.clone());
    Ok(ips)
}

/// 清除所有缓存
pub fn clear_cache() {
    if let Ok(mut cache) = CACHE.write() {
        *cache = HostnameCache {
            full: None,
            short: None,
            domain: None,
            ips: None,
        };
    }
}


fn get_system_hostname() -> Result<String, SysInfoError> {
    let mut buf = [0u8; 256];
    unsafe {
        if libc::gethostname(buf.as_mut_ptr() as *mut libc::c_char, buf.len() - 1) != 0 {
            return Err(SysInfoError::ApiFailed("gethostname"));
        }
        Ok(CStr::from_ptr(buf.as_ptr() as *const libc::c_char)
            .to_str()
            .map_err(|_| SysInfoError::InvalidUtf8Conversion)?
            .to_owned())
    }
}

fn get_system_ips() -> Result<Vec<IpAddr>, SysInfoError> {
    use libc::{getifaddrs, ifaddrs, AF_INET};
    use std::ptr;

    let mut ifap: *mut ifaddrs = ptr::null_mut();
    if unsafe { getifaddrs(&mut ifap) } != 0 {
        return Err(SysInfoError::ApiFailed("getifaddrs"));
    }

    let mut result = Vec::new();
    let mut ifa = ifap;
    while !ifa.is_null() {
        unsafe {
            let ifa_ref = &*ifa;
            if ifa_ref.ifa_addr.is_null() {
                ifa = ifa_ref.ifa_next;
                continue;
            }

            // 只获取IPv4地址且跳过回环接口
            if (*ifa_ref.ifa_addr).sa_family as i32 == AF_INET {
                let addr_ptr = ifa_ref.ifa_addr as *const libc::sockaddr_in;
                let addr = (*addr_ptr).sin_addr.s_addr;
                
                if addr != libc::INADDR_LOOPBACK {
                    result.push(IpAddr::from(addr.to_ne_bytes()));
                }
            }
            ifa = ifa_ref.ifa_next;
        }
    }

    unsafe { libc::freeifaddrs(ifap) };
    Ok(result)
}

#[cfg(unix)]
pub fn system_hostid() -> Result<u32, SysInfoError> {
    let id = unsafe { libc::gethostid() };
    // 处理符号扩展（某些平台返回有符号整数）
    Ok(id as u32)
}

/// 检查终端设备是否活跃（兼容 Linux/macOS）
pub fn is_tty_active(tty_name: &str) -> Result<bool, SysInfoError> {
    use std::path::Path;

    let tty_path = Path::new("/dev").join(tty_name);
    let metadata = std::fs::metadata(&tty_path).map_err(|_| SysInfoError::ApiFailed("stat"))?;

    #[cfg(unix)]
    fn is_char_device(metadata: &std::fs::Metadata) -> bool {
        use std::os::unix::fs::FileTypeExt;
        metadata.file_type().is_char_device()
    }

    #[cfg(not(unix))]
    fn is_char_device(_: &std::fs::Metadata) -> bool {
        false // 非 Unix 系统不支持 TTY 检查
    }

    Ok(is_char_device(&metadata))
}

/// 获取系统启动时间（兼容 Linux/macOS）
pub fn system_boot_time() -> Result<i64, SysInfoError> {
    #[cfg(target_os = "linux")]
    {
        // Linux: 通过 /proc/uptime 计算
        let uptime = std::fs::read_to_string("/proc/uptime")
            .map_err(|_| SysInfoError::ApiFailed("read /proc/uptime"))?;
        let uptime_secs = uptime.split('.').next()
            .and_then(|s| s.parse::<f64>().ok())
            .ok_or(SysInfoError::ApiFailed("parse uptime"))?;
        
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| SysInfoError::ApiFailed("system time"))?;
        Ok(now.as_secs() as i64 - uptime_secs as i64)
    }
}

/// 封装 uname 命令所需的所有系统信息
#[derive(Debug, Clone)]
pub struct UnameInfo {
    pub sysname: String,    // -s: 内核名称 (e.g. "Linux")
    pub nodename: String,   // -n: 主机名 (复用 full_hostname)
    pub release: String,    // -r: 内核版本 (e.g. "5.4.0-91-generic")
    pub version: String,    // -v: 内核构建信息/时间
    pub machine: String,    // -m: 硬件架构 (e.g. "x86_64")
    pub processor: String,  // -p: 处理器类型 (可能与 machine 相同)
    pub platform: String,   // -i: 硬件平台 (e.g. "x86_64")
    pub os_name: String,    // -o: 操作系统名称 (e.g. "GNU/Linux")
}

// ========== 新增实现 ==========

impl UnameInfo {
    /// 获取完整的 uname 信息 (等效于 `uname -a`)
    pub fn all() -> Result<Self, SysInfoError> {
        let mut info = Self::from_uname()?;
        
        // 补充需要额外系统调用的字段
        info.processor = get_processor_type().unwrap_or(info.machine.clone());
        info.platform = info.machine.clone(); // 默认与 machine 相同
        info.os_name = detect_os_name();
        
        Ok(info)
    }

    /// 通过 uname() 系统调用获取基础信息
    fn from_uname() -> Result<Self, SysInfoError> {
        #[cfg(unix)] {
            unsafe {
                let mut uts = std::mem::zeroed::<libc::utsname>();
                if libc::uname(&mut uts) != 0 {
                    return Err(SysInfoError::ApiFailed("uname"));
                }

                Ok(Self {
                    sysname: parse_uname_cstr(&uts.sysname)?,
                    nodename: parse_uname_cstr(&uts.nodename)?,
                    release: parse_uname_cstr(&uts.release)?,
                    version: parse_uname_cstr(&uts.version)?,
                    machine: parse_uname_cstr(&uts.machine)?,
                    processor: String::new(), // 临时空值
                    platform: String::new(),   // 临时空值
                    os_name: String::new(),    // 临时空值
                })
            }
        }
        #[cfg(not(unix))] {
            Err(SysInfoError::UnsupportedPlatform)
        }
    }
}

/// 解析 uname() 返回的 C 字符串字段
fn parse_uname_cstr(bytes: &[libc::c_char]) -> Result<String, SysInfoError> {
    unsafe {
        CStr::from_ptr(bytes.as_ptr())
            .to_str()
            .map(|s| s.trim().to_owned())
            .map_err(|_| SysInfoError::InvalidUtf8Conversion)
    }
}

/// 获取处理器类型 (平台特定实现)
fn get_processor_type() -> Result<String, SysInfoError> {
    #[cfg(target_os = "linux")] {
        // Linux: 从 /proc/cpuinfo 获取 model name
        std::fs::read_to_string("/proc/cpuinfo")
            .map_err(|_| SysInfoError::ApiFailed("read /proc/cpuinfo"))
            .and_then(|s| {
                s.lines()
                    .find(|l| l.starts_with("model name\t"))
                    .map(|l| l.split(':').nth(1).unwrap_or("").trim().to_owned())
                    .ok_or(SysInfoError::ApiFailed("parse cpuinfo"))
            })
    }
}

/// 检测操作系统名称 (硬编码实现)
fn detect_os_name() -> String {
    #[cfg(target_os = "linux")] {
        // 尝试读取 /etc/os-release
        if let Ok(content) = std::fs::read_to_string("/etc/os-release") {
            if let Some(name) = content.lines()
                .find(|l| l.starts_with("PRETTY_NAME="))
                .and_then(|l| l.split('=').nth(1))
            {
                return name.trim_matches('"').to_owned();
            }
        }
        "GNU/Linux".to_owned()
    }
}


/// 获取系统平均负载 (1min, 5min, 15min)
pub fn load_average() -> Result<(f64, f64, f64), SysInfoError> {
    #[cfg(target_os = "linux")] {
        let content = std::fs::read_to_string("/proc/loadavg")
            .map_err(|_| SysInfoError::ApiFailed("read /proc/loadavg"))?;
        
        let loads: Vec<f64> = content
            .split_whitespace()
            .take(3)
            .map(|s| s.parse().map_err(|_| SysInfoError::ApiFailed("parse loadavg")))
            .collect::<Result<_, _>>()?;
            
        match loads[..] {
            [one, five, fifteen] => Ok((one, five, fifteen)),
            _ => Err(SysInfoError::ApiFailed("invalid loadavg format")),
        }
    }
}


// ========== CPU 核心数相关 ==========
lazy_static! {
    static ref CPU_CORES: RwLock<Option<usize>> = RwLock::new(None);
}

/// 获取可用 CPU 核心数 (等效于 `nproc --all`)
pub fn cpu_cores_all() -> Result<usize, SysInfoError> {
    let mut cache = CPU_CORES.write().map_err(|_| SysInfoError::LockPoisoned)?;
    if let Some(cores) = *cache {
        return Ok(cores);
    }

    let cores = get_cpu_cores()?;
    *cache = Some(cores);
    Ok(cores)
}

/// 获取当前进程可用的 CPU 核心数 (等效于 `nproc`)
pub fn cpu_cores_available() -> Result<usize, SysInfoError> {
    #[cfg(unix)] {
        let num = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) };
        if num <= 0 {
            return Err(SysInfoError::ApiFailed("sysconf(_SC_NPROCESSORS_ONLN)"));
        }
        Ok(num as usize)
    }
    #[cfg(not(unix))] {
        cpu_cores_all() // 非 Unix 系统回退到总核心数
    }
}

#[cfg(unix)]
fn get_cpu_cores() -> Result<usize, SysInfoError> {
    // 方法1: 优先使用系统调用
    let sysconf_num = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_CONF) };
    if sysconf_num > 0 {
        return Ok(sysconf_num as usize);
    }

    // 方法2: 回退到解析 /proc/cpuinfo
    #[cfg(target_os = "linux")] {
        let content = std::fs::read_to_string("/proc/cpuinfo")
            .map_err(|_| SysInfoError::ApiFailed("read /proc/cpuinfo"))?;
        Ok(content.matches("processor\t:").count())
    }

    #[cfg(not(target_os = "linux"))] {
        Err(SysInfoError::UnsupportedPlatform)
    }
}