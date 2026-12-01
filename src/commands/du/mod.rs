mod args;
pub use args::DuArgs;
use utilslib::command::Command;

use utilslib::fs::usage::disk::{calculate_usage, DiskUsage};  // 从新的模块路径导入
use std::error::Error;
use std::path::Path;

pub struct DuCommand;

impl Command for DuCommand {
    type Args = DuArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        for path in &args.paths {
            let usage = calculate_usage(
                Path::new(path),
                args.count_links,
                args.summarize,
            )?;

            for entry in usage {
                print_entry(&entry, args.human);
            }
        }
        Ok(())
    }
}

/// 格式化输出
fn print_entry(entry: &DiskUsage, human: bool) {  // 直接使用 DiskUsage 类型
    let size = if human {
        humanize_size(entry.blocks * 512) // GNU du默认显示块数*512
    } else {
        format!("{}", entry.blocks) // 原始块数
    };
    
    println!("{}\t{}", size, entry.path.display());
}

/// 人类可读大小格式化
fn humanize_size(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "K", "M", "G", "T", "P"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;

    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }

    format!("{:.1}{}", size, UNITS[unit_idx])
}


#[cfg(test)]
mod test;