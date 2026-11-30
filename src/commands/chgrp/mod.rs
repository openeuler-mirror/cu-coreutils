// src/lib/fs/chgrp/mod.rs
mod args;
pub use args::ChgrpArgs;
use utilslib::fs::utils;
use utilslib::fs::metadata::FileMetadata;
use utilslib::command::Command;
use std::error::Error;
use std::path::Path;

pub struct ChgrpCommand;

impl Command for ChgrpCommand {
    type Args = ChgrpArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        for file in &args.files {
            let path = Path::new(file);
            if let Err(e) = change_group(path, &args.group, args.recursive, args.silent) {
                if !args.silent {
                    return Err(e);
                }
            }
        }
        Ok(())
    }
}

fn change_group(path: &Path, group: &str, recursive: bool, silent: bool) -> Result<(), Box<dyn Error>> {
    // 验证组是否存在
    let _ = FileMetadata::parse_group(group)?;

    if recursive && path.is_dir() {
        // 递归处理目录
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();
            if let Err(e) = change_group(&path, group, recursive, silent) {
                if !silent {
                    eprintln!("chgrp: {}: {}", path.display(), e);
                }
            }
        }
    }

    // 修改当前文件/目录的组
    if let Err(e) = utils::change_owner(path, None, Some(group)) {
        if !silent {
            return Err(e);
        }
    }

    Ok(())
}

#[cfg(test)]
mod test;