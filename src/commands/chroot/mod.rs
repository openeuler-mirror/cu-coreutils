// src/lib/fs/chroot/mod.rs
mod args;
pub use args::ChrootArgs;
use std::error::Error;
use std::path::Path;
use utilslib::command::Command;

pub struct ChrootCommand;

impl Command for ChrootCommand {
    type Args = ChrootArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let newroot = Path::new(&args.newroot);

        // 1. 验证目标目录
        if !newroot.exists() {
            return Err(format!("cannot change root to '{}': No such directory", args.newroot).into());
        }
        if !newroot.is_dir() {
            return Err(format!("'{}' is not a directory", args.newroot).into());
        }

        // 2. 执行 chroot 系统调用 (Unix only)
        #[cfg(unix)]
        {
            use std::os::unix::fs::chroot;
            chroot(newroot)?;
            std::env::set_current_dir("/")?; // 切换到新根的 /
        }

        #[cfg(not(unix))]
        return Err("chroot is only supported on Unix systems".into());

        // 3. 执行命令（或默认 shell）
        let command = args.command
            .or_else(|| std::env::var("SHELL").ok())
            .unwrap_or_else(|| "/bin/sh".to_string());

        let status = std::process::Command::new(&command)
            .args(args.args)
            .status()?;

        if !status.success() {
            return Err(format!("command '{}' failed with exit code: {:?}", command, status.code()).into());
        }

        Ok(())
    }
}

#[cfg(test)]
mod test;