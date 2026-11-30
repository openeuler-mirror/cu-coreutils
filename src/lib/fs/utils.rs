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

pub fn human_readable_size(size: u64) -> String { todo!() }

#[cfg(unix)]
pub fn get_inode(path: &Path) -> Option<u64> { todo!() }

#[cfg(not(unix))]
pub fn get_inode(_path: &Path) -> Option<u64> { todo!() }

pub fn set_permissions(path: &Path, mode_str: &str) -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(unix)]
pub fn change_owner(
    path: &Path,
    owner: Option<&str>,
    group: Option<&str>
) -> Result<(), Box<dyn Error>> { todo!() }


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