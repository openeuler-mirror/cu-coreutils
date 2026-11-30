use std::path::Path;
use std::os::unix::fs::{MetadataExt, PermissionsExt, FileTypeExt};
use chrono::{DateTime, Local};
use crate::sys::user::{get_user_by_uid, get_group_by_gid, get_user_by_name, get_group_by_name};

pub struct FileMetadata {
    pub file_type: String,
    pub permissions: String,
    pub nlink: u64,
    pub owner: String,
    pub group: String,
    pub size: u64,
    pub modified: String,
    pub inode: Option<u64>,
}

impl FileMetadata {
    pub fn from_path(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let metadata = path.symlink_metadata()?;
        
        let file_type = if path.is_dir() { 
            "d" 
        } else if path.is_symlink() { 
            "l" 
        } else {
            // 添加其他文件类型识别
            match metadata.file_type() {
                ft if ft.is_file() => "-",
                ft if ft.is_symlink() => "l",
                ft if ft.is_block_device() => "b",
                ft if ft.is_char_device() => "c",
                ft if ft.is_fifo() => "p",
                ft if ft.is_socket() => "s",
                _ => "?",
            }
        };
        
        // 现在可以正确调用 mode() 方法
        let mode = metadata.permissions().mode();
        let permissions = format!(
            "{}{}{}{}{}{}{}{}{}",
            if mode & 0o400 != 0 { "r" } else { "-" },
            if mode & 0o200 != 0 { "w" } else { "-" },
            if mode & 0o100 != 0 { "x" } else { "-" },
            if mode & 0o40 != 0 { "r" } else { "-" },
            if mode & 0o20 != 0 { "w" } else { "-" },
            if mode & 0o10 != 0 { "x" } else { "-" },
            if mode & 0o4 != 0 { "r" } else { "-" },
            if mode & 0o2 != 0 { "w" } else { "-" },
            if mode & 0o1 != 0 { "x" } else { "-" },
        );
        
        let owner = match get_user_by_uid(metadata.uid()) {
            Ok(user) => user.name,
            Err(_) => metadata.uid().to_string(),
        };
        
        let group = match get_group_by_gid(metadata.gid()) {
            Ok(group) => group.name,
            Err(_) => metadata.gid().to_string(),
        };
        
        let modified = DateTime::<Local>::from(metadata.modified()?);
        
        Ok(Self {
            file_type: file_type.to_string(),
            permissions,
            nlink: metadata.nlink(),
            owner,
            group,
            size: metadata.len(),
            modified: modified.format("%b %e %H:%M").to_string(),
            inode: Some(metadata.ino()),
        })
    }

    pub fn parse_user(user: &str) -> Result<u32, Box<dyn std::error::Error>> {
        Ok(get_user_by_name(user)?.uid)
    }

    pub fn parse_group(group: &str) -> Result<u32, Box<dyn std::error::Error>> {
        Ok(get_group_by_name(group)?.gid)
    }
}