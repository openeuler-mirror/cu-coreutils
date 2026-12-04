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
fn determine_destination(args: &LnArgs, targets: &[PathBuf]) -> Result<(bool, PathBuf), Box<dyn Error>> {
    // 优先使用 --target-directory
    if let Some(dir) = &args.target_directory {
        let dir_path = PathBuf::from(dir);
        if !dir_path.exists() {
            fs::create_dir_all(&dir_path)?;
        }
        return Ok((true, dir_path));
    }

    // 如果有多个源文件，目标必须是目录
    if targets.len() > 1 {
        if let Some(dest) = &args.link_name_or_directory {
            let dest_path = PathBuf::from(dest);
            if !dest_path.exists() {
                fs::create_dir_all(&dest_path)?;
            }
            return Ok((true, dest_path));
        } else {
            return Err("missing destination directory".into());
        }
    }

    // 单个源文件，目标是链接名
    if let Some(dest) = &args.link_name_or_directory {
        let dest_path = PathBuf::from(dest);
        return Ok((false, dest_path));
    }

    Err("missing link name".into())
}

/// 创建单个链接
fn create_single_link(target: &Path, link_path: &Path, args: &LnArgs) -> Result<(), Box<dyn Error>> {
    // 验证目标文件存在
    if !target.exists() {
        return Err(format!("target file '{}' does not exist", target.display()).into());
    }

    // 确保父目录存在
    if let Some(parent) = link_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent)?;
            if args.verbose {
                println!("created parent directory '{}'", parent.display());
            }
        }
    }

    // 检查是否需要交互确认
    if args.interactive && link_path.exists() && !confirm_overwrite(link_path)? {
        return Ok(());
    }

    // 处理force选项：删除已存在的链接
    if args.force && link_path.exists() {
        fs::remove_file(link_path)?;
    }

    // 创建备份（如果指定）
    if (args.b || args.backup.is_some()) && link_path.exists() {
        create_backup(link_path)?;
    }

    // 创建链接
    if args.symbolic {
        create_symlink(target, link_path)?;
    } else {
        create_hard_link(target, link_path)?;
    }

    // 输出verbose信息
    if args.verbose {
        let link_type = if args.symbolic { "symbolic link" } else { "hard link" };
        println!("created {}: '{}' -> '{}'", link_type, link_path.display(), target.display());
    }

    Ok(())
}

/// 批量创建链接到目录
fn create_links_to_directory(
    targets: &[PathBuf],
    directory: &Path,
    args: &LnArgs
) -> Result<(), Box<dyn Error>> {
    // 确保目标目录存在（如果不存在，前面已经创建了）
    if !directory.exists() {
        return Err(format!("target directory '{}' does not exist", directory.display()).into());
    }
    if !directory.is_dir() {
        return Err(format!("'{}' is not a directory", directory.display()).into());
    }

    // 按顺序处理每个目标文件
    for target in targets {
        // 解析目标文件的完整路径
        let target_absolute = if target.is_absolute() {
            target.clone()
        } else {
            std::env::current_dir()?.join(target)
        };

        if !target_absolute.exists() {
            return Err(format!("target file '{}' does not exist", target.display()).into());
        }

        // 获取目标文件名（用于创建链接）
        let target_name = target_absolute.file_name()
            .ok_or_else(|| format!("invalid target: {}", target.display()))?;
        
        let link_path = directory.join(target_name);
        
        create_single_link(&target_absolute, &link_path, args)?;
    }

    Ok(())
}

/// 交互式确认覆盖
fn confirm_overwrite(path: &Path) -> Result<bool, Box<dyn Error>> {
    print!("overwrite '{}'? [y/N] ", path.display());
    io::stdout().flush()?;
    
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    
    Ok(input.trim().eq_ignore_ascii_case("y"))
}

/// 创建备份文件
fn create_backup(path: &Path) -> Result<(), Box<dyn Error>> {
    let backup_path = path.with_extension("~");
    if path.exists() {
        fs::rename(path, &backup_path)?;
        if std::env::var("VERBOSE").is_ok() {
            println!("backed up '{}' to '{}'", path.display(), backup_path.display());
        }
    }
    Ok(())
}



#[cfg(test)]
mod test;