use std::path::Path;
use utilslib::fs::metadata::FileMetadata;
use utilslib::fs::utils;
use super::args::DirArgs;

pub fn display_entry(path: &Path, args: &DirArgs, is_last: bool) -> Result<(), Box<dyn std::error::Error>> {
    let filename = path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy();
    
    if !args.all && filename.starts_with('.') {
        return Ok(());
    }
    
    if !(args.recursive && path.is_dir()) {
        if args.long {
            display_long_format(path, args)?;  // 传入 args
        } else {
            let filename = path.file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy();
            let colored_name = filename.to_string();
            
            print!("{}{}", colored_name, if is_last { "" } else { " " });
        }
    }
    
    Ok(())
}

fn display_long_format(path: &Path, args: &DirArgs) -> Result<(), Box<dyn std::error::Error>> { todo!() }

pub fn sort_entries(entries: &mut [std::fs::DirEntry], args: &DirArgs) { todo!() }
