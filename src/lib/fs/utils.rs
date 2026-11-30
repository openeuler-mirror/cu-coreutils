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
pub fn set_file_size(path: &Path, size_spec: &str) -> Result<(), Box<dyn Error>> {
    let (new_size, is_relative) = parse_size_spec(size_spec)?;
    
    if !path.exists() {
        File::create(path)?; // 自动创建不存在的文件
    }

    let file = OpenOptions::new().write(true).open(path)?;
    let current_size = file.metadata()?.len();

    let final_size = if is_relative {
        match size_spec.chars().next() {
            Some('+') => current_size + new_size,
            Some('-') => current_size.saturating_sub(new_size),
            _ => new_size, // 不应该发生，因为parse_size_spec已经验证
        }
    } else {
        new_size
    };

    file.set_len(final_size)?;
    Ok(())
}

/// 解析大小规格（返回大小和是否相对）
fn parse_size_spec(s: &str) -> Result<(u64, bool), Box<dyn Error>> {
    let s = s.trim();
    if s.is_empty() {
        return Err("empty size specification".into());
    }

    let (sign, num_str) = match s.chars().next() {
        Some('+') | Some('-') => (Some(s.chars().next().unwrap()), &s[1..]),
        _ => (None, s),
    };

    let (num_str, suffix) = num_str.split_at(
        num_str.find(|c: char| c.is_alphabetic()).unwrap_or(num_str.len())
    );

    let num = num_str.parse::<u64>()?;
    let multiplier = match suffix {
        "" | "B" => 1,
        "K" => 1024,
        "M" => 1024 * 1024,
        "G" => 1024 * 1024 * 1024,
        "T" => 1024 * 1024 * 1024 * 1024,
        _ => return Err(format!("invalid size suffix '{}'", suffix).into()),
    };

    let size = num * multiplier;
    Ok((size, sign.is_some()))
}

/// 删除文件（兼容 GNU unlink 的行为）
pub fn remove_file(path: &Path) -> Result<(), Box<dyn Error>> {
    fs::remove_file(path)?;
    Ok(())
}

/// 删除空目录（GNU rmdir 的基础操作）
pub fn remove_dir(path: &Path) -> Result<(), Box<dyn Error>> {
    fs::remove_dir(path)?;
    Ok(())
}

/// 删除文件或空目录（基础功能）
pub fn remove_path(path: &Path) -> Result<(), Box<dyn Error>> {
    if path.is_dir() {
        fs::remove_dir(path)?; // 仅删除空目录
    } else {
        fs::remove_file(path)?;
    }
    Ok(())
}

/// 递归删除目录（危险操作）
pub fn remove_dir_all(path: &Path) -> Result<(), Box<dyn Error>> {
    fs::remove_dir_all(path)?;
    Ok(())
}

/// 交互式确认删除
pub fn confirm_removal(path: &Path) -> Result<bool, Box<dyn Error>> {
    // 检测LANG环境变量
    let is_chinese = std::env::var("LANG")
        .map(|lang| lang.contains("zh_CN"))
        .unwrap_or(false);
    
    // 判断文件类型
    let file_type = if let Ok(metadata) = path.metadata() {
        if metadata.is_dir() {
            if is_chinese { "目录" } else { "directory" }
        } else if metadata.is_file() {
            if metadata.len() == 0 {
                if is_chinese { "普通空文件" } else { "regular empty file" }
            } else if is_chinese {
                "普通文件"
            } else {
                "regular file"
            }
        } else if is_chinese {
            "文件"
        } else {
            "file"
        }
    } else if is_chinese {
        "文件"
    } else {
        "file"
    };
    
    // 构建提示信息
    let prefix = if is_chinese { "rm: 是否删除" } else { "rm: remove " };
    let suffix = if is_chinese { "？" } else { "?" };
    
    print!("{}{} '{}'{} [y/N] ", prefix, file_type, path.display(), suffix);
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().eq_ignore_ascii_case("y"))
}