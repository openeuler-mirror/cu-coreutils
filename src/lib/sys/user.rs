use std::error::Error;
use std::fmt;
use std::ffi::CStr;
use libc;
use crate::sys::utmp::get_active_sessions;

#[derive(Debug)]
pub enum UserError {
    ApiFailed(&'static str),
    InvalidUtf8Conversion,
    NotFound,
    SessionError(String),  // 新增错误类型
}

impl fmt::Display for UserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ApiFailed(name) => write!(f, "System call '{}' failed", name),
            Self::InvalidUtf8Conversion => write!(f, "Invalid UTF-8 sequence"),
            Self::NotFound => write!(f, "User/group not found"),
            Self::SessionError(e) => write!(f, "Session query failed: {}", e),
        }
    }
}

impl Error for UserError {}

#[derive(Debug, Clone)]
pub struct User {
    pub name: String,
    pub uid: u32,
    pub gid: u32,  // 添加gid字段
}

#[derive(Debug, Clone)]
pub struct Group {
    pub name: String,
    pub gid: u32,
}

// 核心转换函数
fn parse_cstr(s: *const libc::c_char) -> Result<String, UserError> {
    if s.is_null() {
        return Err(UserError::InvalidUtf8Conversion);
    }
    unsafe {
        CStr::from_ptr(s)
            .to_str()
            .map(|s| s.to_owned())
            .map_err(|_| UserError::InvalidUtf8Conversion)
    }
}

// 用户相关操作
pub fn get_user_by_uid(uid: u32) -> Result<User, UserError> {
    unsafe {
        let passwd = libc::getpwuid(uid);
        if passwd.is_null() {
            return Err(UserError::NotFound);
        }
        Ok(User {
            name: parse_cstr((*passwd).pw_name)?, // 这里使用 ? 操作符处理可能的错误
            uid,
            gid: (*passwd).pw_gid,  // 添加gid
        })
    }
}

pub fn get_user_by_name(name: &str) -> Result<User, UserError> {
    unsafe {
        let c_name = std::ffi::CString::new(name).map_err(|_| UserError::InvalidUtf8Conversion)?;
        let passwd = libc::getpwnam(c_name.as_ptr());
        if passwd.is_null() {
            return Err(UserError::NotFound);
        }
        Ok(User {
            name: name.to_string(),
            uid: (*passwd).pw_uid,
            gid: (*passwd).pw_gid,  // 添加gid
        })
    }
}

// 组相关操作
pub fn get_group_by_gid(gid: u32) -> Result<Group, UserError> {
    unsafe {
        let grp = libc::getgrgid(gid);
        if grp.is_null() {
            return Err(UserError::NotFound);
        }
        Ok(Group {
            name: parse_cstr((*grp).gr_name)?,
            gid,
        })
    }
}

pub fn get_group_by_name(name: &str) -> Result<Group, UserError> {
    unsafe {
        let c_name = std::ffi::CString::new(name).map_err(|_| UserError::InvalidUtf8Conversion)?;
        let grp = libc::getgrnam(c_name.as_ptr());
        if grp.is_null() {
            return Err(UserError::NotFound);
        }
        Ok(Group {
            name: name.to_string(),
            gid: (*grp).gr_gid,
        })
    }
}

// 保留原有函数
pub fn get_current_groups() -> Result<Vec<Group>, UserError> {
    unsafe {
        let mut ngroups = libc::getgroups(0, std::ptr::null_mut());
        if ngroups == -1 {
            return Err(UserError::ApiFailed("getgroups (phase 1)"));
        }

        if ngroups == 0 {
            ngroups = 128;
        }

        let mut gids = vec![0u32; ngroups as usize];
        ngroups = libc::getgroups(ngroups, gids.as_mut_ptr());
        if ngroups == -1 {
            return Err(UserError::ApiFailed("getgroups (phase 2)"));
        }

        gids.truncate(ngroups as usize);
        let mut groups: Vec<Group> = gids.into_iter()
            .map(get_group_by_gid)
            .collect::<Result<Vec<_>, _>>()?;
            
        // 按组名排序，与原生coreutils保持一致
        groups.sort_by(|a, b| a.name.cmp(&b.name));
            
        Ok(groups)
    }
}

pub fn get_primary_group(username: &str) -> Result<Group, UserError> {
    let user = get_user_by_name(username)?;
    get_group_by_gid(user.uid)
}

// ========== 新增内容 ==========
// 修改 UserSession 结构体和相关函数
#[derive(Debug, Clone)]
pub struct UserSession {
    pub uid: u32,
    pub login_time: i64,    // Unix 时间戳
    pub tty_device: String, // 例如 "tty1" 或 "pts/0"
    pub pid: i32,          // 新增进程ID字段
}

impl User {
    /// 获取该用户的所有活跃登录会话
    pub fn sessions(&self) -> Result<Vec<UserSession>, UserError> {
        get_user_sessions(self.uid)
    }
}

/// 获取指定UID的活跃会话列表
pub fn get_user_sessions(uid: u32) -> Result<Vec<UserSession>, UserError> {
    // 获取所有活跃会话
    let sessions = get_active_sessions()
        .map_err(|e| UserError::SessionError(e.to_string()))?;
    
    // 转换为UserSession格式并过滤
    Ok(sessions
        .into_iter()
        .filter_map(|s| {
            // 先尝试通过用户名匹配
            match get_user_by_name(&s.username) {
                Ok(user) if user.uid == uid => Some(UserSession {
                    uid: user.uid,
                    login_time: s.login_time,
                    tty_device: s.tty_device,
                    pid: s.session_pid,
                }),
                _ => None,
            }
        })
        .collect())
}
/// 检查用户是否有活跃会话
pub fn has_active_session(uid: u32) -> Result<bool, UserError> {
    Ok(!get_user_sessions(uid)?.is_empty())
}