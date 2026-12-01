mod args;
pub use args::DirnameArgs;
use utilslib::command::Command;
use std::error::Error;
use std::path::Path;

pub struct DirnameCommand;

impl Command for DirnameCommand {
    type Args = DirnameArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        for name in args.names {
            let path = Path::new(&name);
            
            // 使用标准库的parent()方法
            if let Some(parent) = path.parent() {
                if parent.to_string_lossy().is_empty() {
                    // 处理根目录情况
                    print!(".");
                } else {
                    print!("{}", parent.display());
                }
            } else {
                // 无父目录的情况
                print!(".");
            }
            
            // 根据参数控制换行
            if args.zero {
                print!("\0");
            } else {
                println!();
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod test;