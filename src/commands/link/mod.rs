mod args;
pub use args::LinkArgs;
use utilslib::command::Command;
use utilslib::fs::links::create_hard_link;
use std::error::Error;
use std::path::{Path,PathBuf};

pub struct LinkCommand;

impl Command for LinkCommand {
    type Args = LinkArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let target = Path::new(&args.target);
        let mut link_path = PathBuf::from(&args.link_name);
        // 新的纯文件名检测方式
        let is_bare_filename = link_path.components().count() == 1;

        if is_bare_filename {
            link_path = PathBuf::from("./").join(&args.link_name);
        }

        // 验证目标文件存在
        if !target.exists() {
            return Err(format!("目标文件 '{}' 不存在", target.display()).into());
        }

        // 检查父目录是否存在
        if let Some(parent) = link_path.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                return Err(format!(
                    "无法创建链接 '{}': 父目录 '{}' 不存在", 
                    link_path.display(),
                    parent.display()
                ).into());
            }
        }
        
        create_hard_link(target, &link_path)?;
        Ok(())
    }
}

#[cfg(test)]
mod test;
