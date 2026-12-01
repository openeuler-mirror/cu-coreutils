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
fn print_entry(entry: &DiskUsage, human: bool) { todo!() }

/// 人类可读大小格式化
fn humanize_size(bytes: u64) -> String { todo!() }


#[cfg(test)]
mod test;