mod args;
pub use args::DirnameArgs;
use utilslib::command::Command;
use std::error::Error;
use std::path::Path;

pub struct DirnameCommand;

impl Command for DirnameCommand {
    type Args = DirnameArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

#[cfg(test)]
mod test;