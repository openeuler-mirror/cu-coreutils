mod args;
pub use args::EchoArgs;
use utilslib::command::Command;
use std::error::Error;

pub struct EchoCommand;

impl Command for EchoCommand {
    type Args = EchoArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        // 处理转义字符 - 遵循GNU coreutils标准行为
        // 如果显式指定了-e，则启用转义；如果显式指定了-E或都未指定，则禁用转义
        let processed_text = if args.escapes && !args.no_escapes {
            process_escapes(&args.text.join(" "))
        } else {
            // 默认行为：不解释转义序列，直接输出
            args.text.join(" ")
        };

        // 输出文本
        print!("{}", processed_text);
        
        // 处理换行符
        if !args.no_newline {
            println!();
        }
        
        Ok(())
    }
}

/// 处理转义字符
fn process_escapes(input: &str) -> String { todo!() }

#[cfg(test)]
mod test;