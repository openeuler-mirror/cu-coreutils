use std::path::{Path, PathBuf};
use std::fs;
use std::collections::HashSet;
use std::error::Error;
use std::os::unix::fs::MetadataExt;

/// 文件系统空间使用统计 (原 usage.rs 功能)
#[derive(Debug)]
pub struct FilesystemUsage {
    pub total_blocks: u64,
    pub free_blocks: u64,
    pub available_blocks: u64,
    pub block_size: u64,
}

impl FilesystemUsage {
    pub fn total_space(&self) -> u64 {
        self.total_blocks * self.block_size
    }
    
    pub fn free_space(&self) -> u64 {
        self.free_blocks * self.block_size
    }
    
    pub fn available_space(&self) -> u64 {
        self.available_blocks * self.block_size
    }
    
    pub fn used_space(&self) -> u64 {
        self.total_space() - self.free_space()
    }
    
    pub fn total_blocks_1k(&self) -> u64 {
        self.total_blocks * (self.block_size / 1024)
    }
    
    pub fn free_blocks_1k(&self) -> u64 {
        self.free_blocks * (self.block_size / 1024)
    }
    
    pub fn available_blocks_1k(&self) -> u64 {
        self.available_blocks * (self.block_size / 1024)
    }
    
    pub fn used_space_1k(&self) -> u64 {
        self.total_blocks_1k() - self.free_blocks_1k()
    }
    
    pub fn usage_percentage(&self) -> f32 {
        (self.used_space() as f32 / self.total_space() as f32) * 100.0
    }
}

/// 获取文件系统使用情况 (原 usage.rs 功能)
pub fn get_filesystem_usage(path: &Path) -> Result<FilesystemUsage, Box<dyn Error>> {
    #[cfg(unix)]
    {
        use std::ffi::CString;
        use libc::{statvfs, c_char};
        
        let path_cstr = CString::new(path.to_str().ok_or("Invalid path")?)?;
        let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
        
        if unsafe { statvfs(path_cstr.as_ptr() as *const c_char, &mut stats) } != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        
        Ok(FilesystemUsage {
            total_blocks: stats.f_blocks,
            free_blocks: stats.f_bfree,
            available_blocks: stats.f_bavail,
            block_size: stats.f_frsize,
        })
    }
    
    #[cfg(not(unix))]
    {
        Err("Filesystem usage is only available on Unix systems".into())
    }
}

/// 文件/目录磁盘使用统计 (原 disk_usage.rs 功能)
pub mod disk {
    use super::*;
    
    #[derive(Debug)]
    pub struct DiskUsage {
        pub blocks: u64,
        pub bytes: u64,
        pub path: PathBuf,
    }

    pub fn calculate_usage(
        path: &Path,
        count_links: bool,
        summarize: bool,
    ) -> std::io::Result<Vec<DiskUsage>> {
        let mut inodes = HashSet::new();
        let mut results = Vec::new();
        let path = path.canonicalize()?;

        let total_bytes = _calculate(
            &path,
            &path,
            count_links,
            &mut inodes,
            if summarize { None } else { Some(&mut results) },
        )?;

        if summarize {
            results.push(DiskUsage {
                blocks: total_bytes / 512,
                bytes: total_bytes,
                path,
            });
        }

        Ok(results)
    }

    fn _calculate(
        path: &Path,
        initial_path: &Path,
        count_links: bool,
        inodes: &mut HashSet<(u64, u64)>,
        mut results: Option<&mut Vec<DiskUsage>>,
    ) -> std::io::Result<u64> {
        let metadata = path.symlink_metadata()?;
        let mut total_bytes = metadata.blocks() * 512;

        if !count_links {
            let inode = (metadata.dev(), metadata.ino());
            if inodes.contains(&inode) {
                return Ok(0);
            }
            inodes.insert(inode);
        }

        if metadata.is_dir() {
            for entry in fs::read_dir(path)? {
                let entry = entry?;
                total_bytes += _calculate(
                    &entry.path(),
                    initial_path,
                    count_links,
                    inodes,
                    results.as_deref_mut(),
                )?;
            }
        }

        if let Some(ref mut r) = results {
            r.push(DiskUsage {
                blocks: metadata.blocks(),
                bytes: if path == initial_path { total_bytes } else { metadata.blocks() * 512 },
                path: path.to_path_buf(),
            });
        }

        Ok(total_bytes)
    }
}