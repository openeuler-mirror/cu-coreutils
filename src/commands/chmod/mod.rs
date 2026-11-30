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

fn change_permission(path: &str, mode: &str, recursive: bool) -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;