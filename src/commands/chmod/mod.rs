mod args;
pub use args::ChmodArgs;
use utilslib::command::Command;
use utilslib::fs::utils;
use std::error::Error;
use std::path::Path;
use std::fs;

pub struct ChmodCommand;

impl Command for ChmodCommand {
    type Args = ChmodArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

fn change_permission(path: &str, mode: &str, recursive: bool) -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;