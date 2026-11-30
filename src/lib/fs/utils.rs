use std::path::Path;
#[cfg(unix)]
use std::os::unix::fs::{PermissionsExt, MetadataExt};
use std::fs;
use std::fs::{File, OpenOptions};
use std::error::Error;
use crate::sys::user::{get_user_by_name, get_group_by_name}; // 替换 users crate 的依赖
use std::io::{self, Write};

// 保留原有工具函数
pub fn is_executable(path: &Path) -> bool {
    if let Ok(metadata) = path.metadata() {
        let mode = metadata.permissions().mode();
        mode & 0o111 != 0
    } else {
        false
    }
}

pub fn get_symlink_target(path: &Path) -> Option<String> {
    if path.is_symlink() {
        std::fs::read_link(path).ok().map(|p| p.to_string_lossy().into_owned())
    } else {
        None
    }
}

pub fn human_readable_size(size: u64) -> String {
    let units = ["", "K", "M", "G", "T"];
    let mut size = size as f64;
    let mut unit_idx = 0;
    
    while size >= 1024.0 && unit_idx < units.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    
    if unit_idx == 0 {
        // 字节不显示单位
        format!("{}", size as u64)
    } else if size < 10.0 {
        // 小于10K的文件显示一位小数，如3.3K
        format!("{:.1}{}", size, units[unit_idx])
    } else {
        // 大于等于10K的文件显示整数，如33K
        format!("{}{}", size as u64, units[unit_idx])
    }
}

#[cfg(unix)]
pub fn get_inode(path: &Path) -> Option<u64> {
    // 现在可以正确访问 ino() 方法
    std::fs::metadata(path).ok().map(|md| md.ino())
}

#[cfg(not(unix))]
pub fn get_inode(_path: &Path) -> Option<u64> {
    None
}

pub fn set_permissions(path: &Path, mode_str: &str) -> Result<(), Box<dyn Error>> {
    let mode = u32::from_str_radix(mode_str, 8)?;
    let permissions = fs::Permissions::from_mode(mode);
    fs::set_permissions(path, permissions)?;
    Ok(())
}

#[cfg(unix)]
pub fn change_owner(
    path: &Path,
    owner: Option<&str>,
    group: Option<&str>
) -> Result<(), Box<dyn Error>> {
    use std::os::unix::fs::chown as unix_chown;

    // 统一返回 Option<u32>
    let uid = if let Some(owner) = owner {
        Some(get_user_by_name(owner).map(|u| u.uid).map_err(|e| e.to_string())?)
    } else {
        None
    };

    let gid = if let Some(group) = group {
        Some(get_group_by_name(group).map(|g| g.gid).map_err(|e| e.to_string())?)
    } else {
        None
    };

    unix_chown(path, uid, gid)?;
    Ok(())
}


/// 设置文件大小（支持绝对和相对大小）
pub fn set_file_size(path: &Path, size_spec: &str) -> Result<(), Box<dyn Error>> { todo!() }

/// 解析大小规格（返回大小和是否相对）
fn parse_size_spec(s: &str) -> Result<(u64, bool), Box<dyn Error>> { todo!() }

/// 删除文件（兼容 GNU unlink 的行为）
pub fn remove_file(path: &Path) -> Result<(), Box<dyn Error>> { todo!() }

/// 删除空目录（GNU rmdir 的基础操作）
pub fn remove_dir(path: &Path) -> Result<(), Box<dyn Error>> { todo!() }

/// 删除文件或空目录（基础功能）
pub fn remove_path(path: &Path) -> Result<(), Box<dyn Error>> { todo!() }

/// 递归删除目录（危险操作）
pub fn remove_dir_all(path: &Path) -> Result<(), Box<dyn Error>> { todo!() }

/// 交互式确认删除
pub fn confirm_removal(path: &Path) -> Result<bool, Box<dyn Error>> { todo!() }