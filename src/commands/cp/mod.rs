mod args;
pub use args::CpArgs;
use utilslib::command::Command;
use std::env;
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use filetime::FileTime;

pub struct CpCommand;

impl Command for CpCommand {
    type Args = CpArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let dest_path = Path::new(&args.destination);
        
        // 处理多个源文件情况
        if args.sources.len() > 1 {
            if !dest_path.is_dir() {
                return Err("cp: target is not a directory".into());
            }
            
            for source in &args.sources {
                let source_path = Path::new(source);
                let dest = dest_path.join(source_path.file_name().unwrap());
                copy_item(source_path, &dest, &args)?;
            }
        } else {
            // 单个源文件情况 - 修复这里！
            let source_path = Path::new(&args.sources[0]);
            let final_dest = if dest_path.is_dir() {
                // 如果目标是目录，将文件复制到目录内
                dest_path.join(source_path.file_name().unwrap())
            } else {
                // 如果目标是文件路径，直接使用
                dest_path.to_path_buf()
            };
            copy_item(source_path, &final_dest, &args)?;
        }
        
        Ok(())
    }
}

fn copy_item(source: &Path, dest: &Path, args: &CpArgs) -> Result<(), Box<dyn Error>> {
    // 检查源文件是否存在
    if !source.exists() {
        // 对于中文环境，使用中文错误消息
        // 为了测试，直接根据LANG环境变量的第一个字符是否包含'zh'来判断
        let is_chinese = match env::var("LANG") {
            Ok(lang) => {
                lang.starts_with("zh")
            },
            Err(_) => false
        };
        
        if is_chinese {
            eprintln!("cp: 对 '{}' 调用 stat 失败: No such file or directory", source.display());
        } else {
            eprintln!("cp: cannot stat '{}': No such file or directory", source.display());
        }
        // 直接退出而不返回错误，这样不会显示多余的Error信息
        std::process::exit(1);
    }
    
    // 检查是否需要覆盖
    if dest.exists() {
        if args.interactive {
            // 根据系统语言环境显示不同的提示信息
            // 为了测试，直接根据LANG环境变量的第一个字符是否包含'zh'来判断
            let is_chinese = match env::var("LANG") {
                Ok(lang) => {
                    lang.starts_with("zh")
                },
                Err(_) => false
            };
            
            if is_chinese {
                print!("cp: 是否覆盖 '{}'？ ", dest.display());
            } else {
                print!("cp: overwrite '{}'? ", dest.display());
            }
            io::stdout().flush()?;
            
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            
            if !(input.trim().to_lowercase() == "y" || input.trim() == "") {
                return Ok(());
            }
        } else if !args.force {
            return Err(format!("cp: cannot overwrite '{}'", dest.display()).into());
        }
    }

    if source.is_dir() {
        if !args.recursive {
            return Err(format!("cp: -r not specified; omitting directory '{}'", 
                source.display()).into());
        }
        copy_dir(source, dest, args)?;
    } else {
        copy_file(source, dest, args)?;
    }
    
    Ok(())
}

fn copy_file(source: &Path, dest: &Path, args: &CpArgs) -> Result<(), Box<dyn Error>> {
    fs::copy(source, dest)?;
    
    if args.preserve {
        let metadata = source.metadata()?;
        
        // 保留权限
        let permissions = metadata.permissions();
        fs::set_permissions(dest, permissions)?;
        
        // 保留时间戳
        let atime = FileTime::from_last_access_time(&metadata);
        let mtime = FileTime::from_last_modification_time(&metadata);
        filetime::set_file_times(dest, atime, mtime)?;
    }
    
    Ok(())
}

fn copy_dir(source: &Path, dest: &Path, args: &CpArgs) -> Result<(), Box<dyn Error>> {
    if !dest.exists() {
        fs::create_dir(dest)?;
    }

    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let path = entry.path();
        let dest_path = dest.join(entry.file_name());
        
        if path.is_dir() {
            copy_dir(&path, &dest_path, args)?;
        } else {
            copy_file(&path, &dest_path, args)?;
        }
    }
    
    if args.preserve {
        let metadata = source.metadata()?;
        let permissions = metadata.permissions();
        fs::set_permissions(dest, permissions)?;
        
        let atime = FileTime::from_last_access_time(&metadata);
        let mtime = FileTime::from_last_modification_time(&metadata);
        filetime::set_file_times(dest, atime, mtime)?;
    }
    
    Ok(())
}

#[cfg(test)]
mod test;