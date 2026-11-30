// src/lib/fs/chroot/mod.rs
mod args;
pub use args::ChrootArgs;
use std::error::Error;
use std::path::Path;
use utilslib::command::Command;

pub struct ChrootCommand;

impl Command for ChrootCommand {
    type Args = ChrootArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

#[cfg(test)]
mod test;