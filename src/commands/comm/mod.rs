// src/lib/io/comm/mod.rs
mod args;
pub use args::CommArgs;
use utilslib::io::BufferedInput;
use std::cmp::Ordering;
use std::error::Error;
use std::io::{BufRead, Write};
use utilslib::command::Command;

pub struct CommCommand;

impl CommCommand {
    fn compare_lines(
        file1: &mut BufferedInput,
        file2: &mut BufferedInput,
        args: &CommArgs,
    ) -> Result<(), Box<dyn Error>> { todo!() }
}

impl Command for CommCommand {
    type Args = CommArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

#[cfg(test)]
mod test;