mod args;
pub use args::BasenameArgs;
use utilslib::command::Command;
use std::error::Error;
use std::path::Path;

pub struct BasenameCommand;

impl Command for BasenameCommand {
    type Args = BasenameArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

fn print_basename(name: &str, suffix: Option<&str>) -> Result<(), Box<dyn Error>> { todo!() }


#[cfg(test)]
mod test;