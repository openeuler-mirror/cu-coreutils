mod args;
pub use args::{KillArgs, Signal};
use utilslib::command::Command;
use std::error::Error;

pub struct KillCommand;

impl Command for KillCommand {
    type Args = KillArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

#[cfg(test)]
mod test;