mod args;
pub use args::ChownArgs;
use utilslib::command::Command;
use utilslib::fs::{utils, metadata::FileMetadata};
use std::error::Error;
use std::path::{Path};
use std::fs;


pub struct ChownCommand;

impl Command for ChownCommand {
    type Args = ChownArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
    // 解析所有者/组信息
    let (owner, group) = parse_owner_group(&args.owner_group, &args.reference)?;
    
    let mut had_errors = false;
    
    for file in &args.files {
        if let Err(e) = change_ownership(file, owner.as_deref(), group.as_deref(), &args) {
            had_errors = true;
            if !args.silent {
                eprintln!("chown: {}", e);
            }
            if !args.recursive {
                // 非递归模式下，遇到第一个错误就返回（除非是静默模式）
                if !args.silent {
                    return Err(e);
                }
            }
            // 递归模式下继续处理其他文件
        }
    }
    
    // 静默模式下，即使有错误也返回成功
    if had_errors && !args.silent {
        return Err("some files could not be processed".into());
    }
    
    Ok(())
}
}

/// 解析所有者/组字符串
fn parse_owner_group(
    spec: &str,
    reference: &Option<String>
) -> Result<(Option<String>, Option<String>), Box<dyn Error>> {
    if let Some(ref_file) = reference {
        // 使用参考文件的所有者/组
        let meta = FileMetadata::from_path(Path::new(ref_file))?;
        return Ok((Some(meta.owner), Some(meta.group)));
    }

    // 解析 user:group 格式
    let parts: Vec<&str> = spec.split(':').collect();
    match parts.len() {
        1 => {
            if spec.starts_with(':') {
                // :group 格式
                Ok((None, Some(parts[0][1..].to_string())))
            } else {
                // user 格式
                Ok((Some(parts[0].to_string()), None))
            }
        }
        2 => Ok((
            if parts[0].is_empty() { None } else { Some(parts[0].to_string()) },
            if parts[1].is_empty() { None } else { Some(parts[1].to_string()) },
        )),
        _ => Err("Invalid owner:group specification. Use [user][:group] format".into()),
    }
}

/// 修改文件/目录所有者
fn change_ownership(
    path: &str,
    owner: Option<&str>,
    group: Option<&str>,
    args: &ChownArgs
) -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;