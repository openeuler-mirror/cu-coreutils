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

fn display_long_format(path: &Path, args: &DirArgs) -> Result<(), Box<dyn std::error::Error>> {
    let metadata = FileMetadata::from_path(path)?;
    
    let size_str = if args.human_readable {
        utils::human_readable_size(metadata.size)
    } else {
        format!("{:>8}", metadata.size)
    };

    let inode_str = if args.inode {
        format!("{:>8} ", metadata.inode.unwrap_or(0))
    } else {
        String::new()
    };

    let symlink_target = if path.is_symlink() {
        format!(" -> {}", utils::get_symlink_target(path).unwrap_or_default())
    } else {
        String::new()
    };
    
    let filename = path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy();
    let colored_name = filename.to_string();

    println!(
        "{}{}{}{} {:>2} {:<8} {:<8} {}{} {} {}{}",
        metadata.file_type,
        &metadata.permissions[0..3],
        &metadata.permissions[3..6],
        &metadata.permissions[6..9],
        metadata.nlink,
        metadata.owner,
        metadata.group,
        inode_str,  // 新增 inode 显示
        size_str,   // 修改为支持 human-readable
        metadata.modified,
        colored_name,
        symlink_target
    );
    
    Ok(())
}

pub fn sort_entries(entries: &mut [std::fs::DirEntry], args: &DirArgs) {
    entries.sort_by(|a, b| {
        if args.time {
            a.metadata().unwrap().modified().unwrap()
                .cmp(&b.metadata().unwrap().modified().unwrap())
        } else if args.size {
            let a_size = a.metadata().unwrap().len();
            let b_size = b.metadata().unwrap().len();
            b_size.cmp(&a_size)  // 大的在前
        } else if args.sort_extension {
            // 修复：使用 let 绑定扩展生命周期
            let a_ext = a.path().extension().map(|s| s.to_os_string()).unwrap_or_default();
            let b_ext = b.path().extension().map(|s| s.to_os_string()).unwrap_or_default();
            a_ext.cmp(&b_ext)
        } else {
            a.file_name().cmp(&b.file_name())
        }
    });
    
    if args.reverse {
        entries.reverse();
    }
}
