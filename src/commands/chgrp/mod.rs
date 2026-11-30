// src/lib/fs/chgrp/mod.rs
mod args;
pub use args::ChgrpArgs;
use utilslib::fs::utils;
use utilslib::fs::metadata::FileMetadata;
use utilslib::command::Command;
use std::error::Error;
use std::path::Path;

pub struct ChgrpCommand;

impl Command for ChgrpCommand {
    type Args = ChgrpArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        for file in &args.files {
            let path = Path::new(file);
            if let Err(e) = change_group(path, &args.group, args.recursive, args.silent) {
                if !args.silent {
                    return Err(e);
                }
            }
        }
        Ok(())
    }
}

fn change_group(path: &Path, group: &str, recursive: bool, silent: bool) -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;