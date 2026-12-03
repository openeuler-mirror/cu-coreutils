mod args;
pub use args::HeadArgs;
use utilslib::command::Command;
use utilslib::io::InputSource;
use std::error::Error;
use std::io::{self, Write, Read};

/// GNU兼容的head命令实现
pub struct HeadCommand;

impl Command for HeadCommand {
    type Args = HeadArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

fn head_by_bytes(source: &mut InputSource, bytes: usize) -> io::Result<()> { todo!() }

fn head_by_lines(source: &mut InputSource, lines: usize) -> io::Result<()> { todo!() }

#[cfg(test)]
mod test;