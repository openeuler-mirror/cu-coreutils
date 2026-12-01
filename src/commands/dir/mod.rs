mod args;
pub use args::DirArgs;
use utilslib::command::Command;
mod display;
use display::{display_entry, sort_entries};
use std::error::Error;
use std::path::Path;

pub struct DirCommand;

impl Command for DirCommand {
    type Args = DirArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        list_directory(&args.path, &args)?;
        Ok(())
    }
}

fn list_directory(path: &str, args: &DirArgs) -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;