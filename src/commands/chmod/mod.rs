mod args;
pub use args::ChmodArgs;
use utilslib::command::Command;
use utilslib::fs::utils;
use std::error::Error;
use std::path::Path;
use std::fs;

pub struct ChmodCommand;

impl Command for ChmodCommand {
    type Args = ChmodArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        // 验证权限模式格式
        if !args.numeric_mode.chars().all(|c| c.is_digit(8)) {
            return Err("Invalid mode: must be octal digits".into());
        }

        // 处理每个文件/目录
        for file in &args.files {
            change_permission(file, &args.numeric_mode, args.recursive)?;
        }
        
        Ok(())
    }
}

fn change_permission(path: &str, mode: &str, recursive: bool) -> Result<(), Box<dyn Error>> {
    let path = Path::new(path);
    
    if !path.exists() {
        return Err(format!("chmod: cannot access '{}': No such file or directory", 
            path.display()).into());
    }

    // 设置权限
    utils::set_permissions(path, mode)?;

    // 递归处理
    if recursive && path.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            change_permission(&entry.path().to_string_lossy(), mode, recursive)?;
        }
    }
    
    Ok(())
}

#[cfg(test)]
mod test;