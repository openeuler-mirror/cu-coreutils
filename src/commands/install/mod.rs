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
) -> Result<(), Box<dyn Error>> {
    if args.verbose {
        println!("installing '{}' to '{}'", source.display(), target.display());
    }
    
    // Create parent directories if needed
    if let Some(parent) = target.parent() {
        if !parent.exists() {
            create_single_directory(parent, args.mode.as_deref(), &None, &None, false)?;
        }
    }
    
    // Check if target exists and handle backup/compare
    if target.exists() {
        if args.compare && files_identical(source, target)? {
            if args.verbose {
                println!("'{}' unchanged, skipping", target.display());
            }
            return Ok(());
        }
        
        if args.backup {
            let backup_name = if let Some(_ext) = target.extension() {
                format!("{}.{}", target.file_stem().unwrap().to_string_lossy(), args.backup_suffix)
            } else {
                format!("{}{}", target.file_name().unwrap().to_string_lossy(), args.backup_suffix)
            };
            
            let backup_path = target.with_file_name(backup_name);
            fs::rename(target, &backup_path)?;
            if args.verbose {
                println!("backed up '{}' to '{}'", target.display(), backup_path.display());
            }
        }
    }
    
    // Copy the file
    copy_file(source, target)?;
    if args.verbose {
        println!("copied '{}' to '{}'", source.display(), target.display());
    }
    
    // Set permissions
    if let Some(mode) = &args.mode {
        set_permissions(target, mode)?;
        if args.verbose {
            println!("set permissions of '{}' to {}", target.display(), mode);
        }
    } else if is_executable(source) {
        // Make executable if source was executable
        let mut perms = fs::metadata(target)?.permissions();
        perms.set_mode(perms.mode() | 0o111); // Add execute bits
        fs::set_permissions(target, perms)?;
        if args.verbose {
            println!("set executable permissions on '{}'", target.display());
        }
    }
    
    // Set ownership
    if let Some(owner) = &args.owner {
        let (user, group) = parse_owner_spec(owner)?;
        change_owner(target, user.as_deref(), group.as_deref())?;
        if args.verbose {
            println!("set ownership of '{}' to {}", target.display(), owner);
        }
    } else if let Some(group) = &args.group {
        change_owner(target, None, Some(group))?;
        if args.verbose {
            println!("set group of '{}' to {}", target.display(), group);
        }
    }
    
    // Preserve timestamps if requested
    if args.preserve_timestamps {
        let metadata = fs::metadata(source)?;
        let modified = metadata.modified()?;
        filetime::set_file_mtime(target, filetime::FileTime::from_system_time(modified))?;
        if args.verbose {
            println!("preserved timestamps on '{}'", target.display());
        }
    }
    
    Ok(())
}

fn create_directories(
    path: &Path,
    mode: Option<&str>,
    owner: &Option<String>,
    group: &Option<String>,
    verbose: bool,
) -> Result<(), Box<dyn Error>> {
    if !path.exists() {
        fs::create_dir_all(path)?;
        if verbose {
            println!("created directory '{}'", path.display());
        }
    }
    
    // Set permissions if specified
    if let Some(mode) = mode {
        set_permissions(path, mode)?;
        if verbose {
            println!("set permissions of '{}' to {}", path.display(), mode);
        }
    }
    
    // Set ownership if specified
    if let Some(owner) = owner {
        let (user, group_spec) = parse_owner_spec(owner)?;
        change_owner(path, user.as_deref(), group_spec.as_deref())?;
        if verbose {
            println!("set ownership of '{}' to {}", path.display(), owner);
        }
    } else if let Some(group) = group {
        change_owner(path, None, Some(group))?;
        if verbose {
            println!("set group of '{}' to {}", path.display(), group);
        }
    }
    
    Ok(())
}

fn create_single_directory(
    path: &Path,
    mode: Option<&str>,
    owner: &Option<String>,
    group: &Option<String>,
    verbose: bool,
) -> Result<(), Box<dyn Error>> {
    if !path.exists() {
        fs::create_dir(path)?;
        if verbose {
            println!("created directory '{}'", path.display());
        }
    }
    
    // Set permissions if specified
    if let Some(mode) = mode {
        set_permissions(path, mode)?;
        if verbose {
            println!("set permissions of '{}' to {}", path.display(), mode);
        }
    }
    
    // Set ownership if specified
    if let Some(owner) = owner {
        let (user, group_spec) = parse_owner_spec(owner)?;
        change_owner(path, user.as_deref(), group_spec.as_deref())?;
        if verbose {
            println!("set ownership of '{}' to {}", path.display(), owner);
        }
    } else if let Some(group) = group {
        change_owner(path, None, Some(group))?;
        if verbose {
            println!("set group of '{}' to {}", path.display(), group);
        }
    }
    
    Ok(())
}

fn copy_file(source: &Path, target: &Path) -> Result<(), Box<dyn Error>> {
    let mut source_file = File::open(source)?;
    let mut target_file = File::create(target)?;
    
    let mut buffer = [0; 8192];
    loop {
        let bytes_read = source_file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        target_file.write_all(&buffer[..bytes_read])?;
    }
    
    // Copy permissions from source
    let metadata = fs::metadata(source)?;
    fs::set_permissions(target, metadata.permissions())?;
    
    Ok(())
}

fn files_identical(file1: &Path, file2: &Path) -> Result<bool, Box<dyn Error>> {
    if fs::metadata(file1)?.len() != fs::metadata(file2)?.len() {
        return Ok(false);
    }
    
    let mut f1 = File::open(file1)?;
    let mut f2 = File::open(file2)?;
    let mut buf1 = [0; 8192];
    let mut buf2 = [0; 8192];
    
    loop {
        let n1 = f1.read(&mut buf1)?;
        let n2 = f2.read(&mut buf2)?;
        
        if n1 != n2 {
            return Ok(false);
        }
        if n1 == 0 {
            break;
        }
        if buf1[..n1] != buf2[..n2] {
            return Ok(false);
        }
    }
    
    Ok(true)
}

fn parse_owner_spec(spec: &str) -> Result<(Option<String>, Option<String>), Box<dyn Error>> {
    let parts: Vec<&str> = spec.split(':').collect();
    match parts.len() {
        1 => Ok((Some(parts[0].to_string()), None)),
        2 => Ok((Some(parts[0].to_string()), Some(parts[1].to_string()))),
        _ => Err("invalid owner specification format".into()),
    }
}

#[cfg(test)]
mod test;