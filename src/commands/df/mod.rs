mod args;
pub use args::DfArgs;
use utilslib::command::Command;
use utilslib::fs::{usage, utils};
use utilslib::sys::mount;
use std::error::Error;
use std::path::Path;

pub struct DfCommand;

impl Command for DfCommand {
    type Args = DfArgs;
    
    fn execute(mut args: Self::Args) -> Result<(), Box<dyn Error>> {
        // 确保-H选项也能触发人类可读格式
        if args.human_readable_alias {
            args.human = true;
        }
        // 获取挂载点列表
        let mounts = if args.files.is_empty() {
            mount::get_mounts(args.all)?
        } else {
            // 如果指定了文件/设备，只显示相关的挂载点
            args.files.iter()
                .filter_map(|f| mount::get_mount_for_path(Path::new(f)).ok())
                .collect()
        };
        
        // 打印表头
        print_header(&args);
        
        // 处理每个挂载点
        for m in mounts {
            // 排除指定类型的文件系统
            if let Some(exclude) = &args.exclude_type {
                if m.fs_type == *exclude {
                    continue;
                }
            }
            
            match usage::get_filesystem_usage(Path::new(&m.mount_point)) {
                Ok(usage) => {
                    // 正常显示可访问的文件系统
                    print_mount_info(&m, &usage, &args);
                },
                Err(_) if args.all => {
                    // -a 模式下显示无法访问的文件系统
                    print_unaccessible_mount(&m, &args);
                },
                Err(_) => continue,
            }
        }
        
        Ok(())
    }
}

/// 打印表头
fn print_header(args: &DfArgs) {
    if args.print_type {
        println!("{:<20} {:<10} {:<10} {:<10} {:<10} {:<5} {:<}", 
            "Filesystem", "Type", "1K-blocks", "Used", "Avail", "Use%", "Mounted on");
    } else {
        println!("{:<20} {:<10} {:<10} {:<10} {:<5} {:<}", 
            "Filesystem", "1K-blocks", "Used", "Avail", "Use%", "Mounted on");
    }
}

/// 打印可访问挂载点的信息
fn print_mount_info(
    mount: &mount::MountInfo, 
    usage: &usage::FilesystemUsage, 
    args: &DfArgs
) {
    let size = if args.human {
        utils::human_readable_size(usage.total_space())
    } else {
        usage.total_blocks_1k().to_string()
    };
    
    let used = if args.human {
        utils::human_readable_size(usage.used_space())
    } else {
        usage.used_space_1k().to_string()
    };
    
    let avail = if args.human {
        utils::human_readable_size(usage.available_space())
    } else {
        usage.available_blocks_1k().to_string()
    };
    
    let usage_percent = usage.usage_percentage();
    
    // 确保使用率百分比格式化为简洁的字符串，便于awk提取
    let usage_percent_str = format!("{:.0}%", usage_percent);
    
    if args.print_type {
        println!("{:<20} {:<10} {:<10} {:<10} {:<10} {:<5} {:<}", 
            mount.device,
            mount.fs_type,
            size,
            used,
            avail,
            usage_percent_str,
            mount.mount_point);
    } else {
        println!("{:<20} {:<10} {:<10} {:<10} {:<5} {:<}", 
            mount.device,
            size,
            used,
            avail,
            usage_percent_str,
            mount.mount_point);
    }
}

/// 打印无法访问的挂载点信息
fn print_unaccessible_mount(mount: &mount::MountInfo, args: &DfArgs) {
    if args.print_type {
        println!("{:<20} {:<10} {:<10} {:<10} {:<5} {:<10} {:<}", 
            mount.device,
            mount.fs_type,
            "-", "-", "-", "-",
            mount.mount_point);
    } else {
        println!("{:<20} {:<10} {:<10} {:<5} {:<10} {:<}", 
            mount.device,
            "-", "-", "-", "-",
            mount.mount_point);
    }
}

#[cfg(test)]
mod test;