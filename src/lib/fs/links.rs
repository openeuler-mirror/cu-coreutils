use std::path::Path;
use std::io;

/// 链接操作错误类型（简化版）
#[derive(Debug)]
pub enum LinkError {
    CrossDevice,
    AlreadyExists,
    UnsupportedOperation,
    IoError(io::Error),
}

impl std::fmt::Display for LinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CrossDevice => write!(f, "Hard links across devices are not allowed"),
            Self::AlreadyExists => write!(f, "Link path already exists"),
            Self::UnsupportedOperation => write!(f, "Operation not supported on this platform"),
            Self::IoError(e) => write!(f, "IO error: {}", e),
        }
    }
}

impl std::error::Error for LinkError {}

impl From<io::Error> for LinkError {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::AlreadyExists => Self::AlreadyExists,
            _ => Self::IoError(e),
        }
    }
}

// 在 links.rs 中修改 create_hard_link 函数
pub fn create_hard_link(target: &Path, link_path: &Path) -> Result<(), LinkError> {
    // 检查是否跨设备
    if !same_device(target, link_path)? {
        return Err(LinkError::CrossDevice);
    }
    
    std::fs::hard_link(target, link_path)?;
    Ok(())
}

// 添加辅助函数检查是否在同一设备
fn same_device(target: &Path, link_path: &Path) -> Result<bool, io::Error> {
    #[cfg(unix)] {
        use std::os::unix::fs::MetadataExt;
        let target_meta = std::fs::metadata(target)?;
        let link_meta = std::fs::metadata(link_path.parent().unwrap_or(Path::new(".")))?;
        Ok(target_meta.dev() == link_meta.dev())
    }
    #[cfg(not(unix))] {
        Ok(true) // 在非Unix系统上不检查
    }
}

/// 创建符号链接
pub fn create_symlink(target: &Path, link_path: &Path) -> Result<(), LinkError> {
    #[cfg(unix)] {
        std::os::unix::fs::symlink(target, link_path)
            .map_err(LinkError::from)
    }
}