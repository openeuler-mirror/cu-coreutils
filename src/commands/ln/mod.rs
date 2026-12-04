mod args;
pub use args::LnArgs;
use utilslib::command::Command;
use utilslib::fs::links::{create_hard_link, create_symlink};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::io::{self, Write};
use std::fs;

pub struct LnCommand;

impl Command for LnCommand {
    type Args = LnArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let targets: Vec<PathBuf> = args.targets.iter().map(PathBuf::from).collect();
        
        // 确定目标类型：是目录还是单个链接名
        let (is_directory_target, destination) = determine_destination(&args, &targets)?;

        if is_directory_target {
            // 批量模式：创建多个链接到目录
            create_links_to_directory(&targets, &destination, &args)
        } else {
            // 单个模式：创建单个链接
            if targets.len() != 1 {
                return Err("multiple targets specified but destination is not a directory".into());
            }
            create_single_link(&targets[0], &destination, &args)
        }
    }
}

/// 确定目标类型（目录还是单个链接文件）
fn determine_destination(args: &LnArgs, targets: &[PathBuf]) -> Result<(bool, PathBuf), Box<dyn Error>> { todo!() }

/// 创建单个链接
fn create_single_link(target: &Path, link_path: &Path, args: &LnArgs) -> Result<(), Box<dyn Error>> { todo!() }

/// 批量创建链接到目录
fn create_links_to_directory(
    targets: &[PathBuf],
    directory: &Path,
    args: &LnArgs
) -> Result<(), Box<dyn Error>> { todo!() }

/// 交互式确认覆盖
fn confirm_overwrite(path: &Path) -> Result<bool, Box<dyn Error>> { todo!() }

/// 创建备份文件
fn create_backup(path: &Path) -> Result<(), Box<dyn Error>> { todo!() }



#[cfg(test)]
mod test;