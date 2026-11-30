use std::path::Path;
use std::error::Error;

#[derive(Debug, Clone)]
pub struct MountInfo {
    pub device: String,
    pub mount_point: String,
    pub fs_type: String,
    pub options: String,
}

/// 获取系统所有挂载点信息
pub fn get_mounts(include_all: bool) -> Result<Vec<MountInfo>, Box<dyn Error>> { todo!() }

/// 获取指定路径所在的挂载点信息
pub fn get_mount_for_path(path: &Path) -> Result<MountInfo, Box<dyn Error>> { todo!() }

/// 判断是否为伪文件系统（按 GNU df 的标准）
fn is_pseudo_filesystem(mount: &MountInfo) -> bool { todo!() }

