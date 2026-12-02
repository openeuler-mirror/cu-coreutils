// src/commands/factor/mod.rs
mod args;
pub use args::FactorArgs;
use utilslib::command::Command;
use utilslib::math::factorize;
use std::error::Error;

/// GNU compatible factor command implementation
pub struct FactorCommand;

impl Command for FactorCommand {
    type Args = FactorArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

/// Process standard input
fn process_stdin() -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;