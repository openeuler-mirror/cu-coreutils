mod args;
pub use args::EchoArgs;
use utilslib::command::Command;
use std::error::Error;

pub struct EchoCommand;

impl Command for EchoCommand {
    type Args = EchoArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

/// 处理转义字符
fn process_escapes(input: &str) -> String { todo!() }

#[cfg(test)]
mod test;