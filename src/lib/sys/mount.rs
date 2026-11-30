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
pub fn get_mounts(include_all: bool) -> Result<Vec<MountInfo>, Box<dyn Error>> {
    #[cfg(unix)]
    {
        use std::fs::File;
        use std::io::{BufRead, BufReader};
        
        let file = File::open("/proc/mounts")?;
        let mut mounts = Vec::new();
        
        for line in BufReader::new(file).lines() {
            let line = line?;
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                mounts.push(MountInfo {
                    device: parts[0].to_string(),
                    mount_point: parts[1].to_string(),
                    fs_type: parts[2].to_string(),
                    options: parts[3].to_string(),
                });
            }
        }
        
        if !include_all {
            mounts.retain(|m| !is_pseudo_filesystem(m));
        }
        
        Ok(mounts)
    }
    
    #[cfg(not(unix))]
    {
        Err("Mount information is only available on Unix systems".into())
    }
}

/// 获取指定路径所在的挂载点信息
pub fn get_mount_for_path(path: &Path) -> Result<MountInfo, Box<dyn Error>> {
    let canonical_path = path.canonicalize()?;
    let mounts = get_mounts(true)?; // 获取所有挂载点
    
    // 找到最长的匹配前缀（最具体的挂载点）
    mounts.into_iter()
        .filter(|m| canonical_path.starts_with(&m.mount_point))
        .max_by_key(|m| m.mount_point.len())
        .ok_or_else(|| format!("No mount point found for path: {}", path.display()).into())
}

/// 判断是否为伪文件系统（按 GNU df 的标准）
fn is_pseudo_filesystem(mount: &MountInfo) -> bool {
    let pseudo_types = [
        "proc", "sysfs", "devtmpfs", "devpts", 
        "securityfs", "cgroup", "cgroup2", "pstore", "efivarfs",
        "autofs", "debugfs", "tracefs", "configfs", "hugetlbfs",
        "mqueue", "fusectl", "ramfs", "overlay", "binfmt_misc",
        "rpc_pipefs", "nfsd", "nsfs", "selinuxfs", "fuse.gvfsd-fuse",
    ];
    
    pseudo_types.contains(&mount.fs_type.as_str()) ||
    mount.device == "none" ||
    mount.device.starts_with("sunrpc") ||
    mount.mount_point.starts_with("/proc/") ||
    mount.mount_point.starts_with("/sys/") ||
    mount.mount_point.starts_with("/dev/") ||
    //mount.mount_point.starts_with("/run/") ||
    // 特殊处理：/snap/* 通常是 loop 设备
    (mount.device.starts_with("/dev/loop") && !mount.mount_point.starts_with("/media/"))
}

