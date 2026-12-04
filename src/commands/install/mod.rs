mod args;
pub use args::InstallArgs;

use utilslib::command::Command;
use utilslib::fs::utils::{set_permissions, change_owner, is_executable};
use std::error::Error;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::os::unix::fs::PermissionsExt;

pub struct InstallCommand;

impl Command for InstallCommand {
    type Args = InstallArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let target_path = match args.target() {
            Some(target) => Path::new(target),
            None => return Err("missing target argument".into()),
        };
        
        // Handle directory creation mode (-d option)
        if args.directory {
            // For -d option, sources should be empty or ignored
            if !args.sources().is_empty() && args.verbose {
                println!("warning: ignoring source arguments with -d option");
            }
            return create_directories(target_path, args.mode.as_deref(), &args.owner, &args.group, args.verbose);
        }
        
        let sources = args.sources();
        
        // For file installation, sources are required
        if sources.is_empty() {
            return Err("missing file operand".into());
        }
        
        // 检查多个源文件时，目标应该是一个目录（或者可以创建为目录）
        let multiple_sources = sources.len() > 1;
        
        // 判断最终目标：如果是多个源文件，目标应该被视为目录
        // 如果是单个源文件，目标可能是文件或目录
        for source in sources {
            let source_path = Path::new(source);
            if !source_path.exists() {
                return Err(format!("source file '{}' does not exist", source).into());
            }
            
            let final_target = if multiple_sources {
                // 多个源文件：目标必须是目录（或可以创建为目录）
                if !target_path.exists() {
                    // 如果目标不存在，创建为目录
                    fs::create_dir_all(target_path)?;
                    if args.verbose {
                        println!("created directory '{}'", target_path.display());
                    }
                }
                
                if !target_path.is_dir() {
                    return Err(format!("target '{}' is not a directory", target_path.display()).into());
                }
                
                target_path.join(source_path.file_name().unwrap())
            } else {
                // 单个源文件：目标可能是文件或目录
                if target_path.exists() && target_path.is_dir() {
                    // 目标是已存在的目录，安装到目录下
                    target_path.join(source_path.file_name().unwrap())
                } else {
                    // 目标是文件或不存在的路径
                    target_path.to_path_buf()
                }
            };
            
            install_file(source_path, &final_target, &args)?;
        }
        
        Ok(())
    }
}

fn install_file(
    source: &Path,
    target: &Path,
    args: &InstallArgs,
) -> Result<(), Box<dyn Error>> { todo!() }

fn create_directories(
    path: &Path,
    mode: Option<&str>,
    owner: &Option<String>,
    group: &Option<String>,
    verbose: bool,
) -> Result<(), Box<dyn Error>> { todo!() }

fn create_single_directory(
    path: &Path,
    mode: Option<&str>,
    owner: &Option<String>,
    group: &Option<String>,
    verbose: bool,
) -> Result<(), Box<dyn Error>> { todo!() }

fn copy_file(source: &Path, target: &Path) -> Result<(), Box<dyn Error>> { todo!() }

fn files_identical(file1: &Path, file2: &Path) -> Result<bool, Box<dyn Error>> { todo!() }

fn parse_owner_spec(spec: &str) -> Result<(Option<String>, Option<String>), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;