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

fn copy_item(source: &Path, dest: &Path, args: &CpArgs) -> Result<(), Box<dyn Error>> { todo!() }

fn copy_file(source: &Path, dest: &Path, args: &CpArgs) -> Result<(), Box<dyn Error>> { todo!() }

fn copy_dir(source: &Path, dest: &Path, args: &CpArgs) -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;