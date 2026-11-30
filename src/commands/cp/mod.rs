mod args;
pub use args::CpArgs;
use utilslib::command::Command;
use std::env;
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use filetime::FileTime;

pub struct CpCommand;

impl Command for CpCommand {
    type Args = CpArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

fn copy_item(source: &Path, dest: &Path, args: &CpArgs) -> Result<(), Box<dyn Error>> { todo!() }

fn copy_file(source: &Path, dest: &Path, args: &CpArgs) -> Result<(), Box<dyn Error>> { todo!() }

fn copy_dir(source: &Path, dest: &Path, args: &CpArgs) -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;