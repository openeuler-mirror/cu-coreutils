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
    pub fn from_path(path: &Path) -> Result<Self, Box<dyn std::error::Error>> { todo!() }

    pub fn parse_user(user: &str) -> Result<u32, Box<dyn std::error::Error>> { todo!() }

    pub fn parse_group(group: &str) -> Result<u32, Box<dyn std::error::Error>> { todo!() }
}