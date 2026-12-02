mod args;
pub use args::EnvArgs;
use utilslib::command::Command;
use utilslib::env;
use std::error::Error;

pub struct EnvCommand;

impl Command for EnvCommand {
    type Args = EnvArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

#[cfg(test)]
mod test;