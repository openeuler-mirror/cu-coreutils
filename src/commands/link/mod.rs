mod args;
pub use args::LinkArgs;
use utilslib::command::Command;
use utilslib::fs::links::create_hard_link;
use std::error::Error;
use std::path::{Path,PathBuf};

pub struct LinkCommand;

impl Command for LinkCommand {
    type Args = LinkArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

#[cfg(test)]
mod test;
