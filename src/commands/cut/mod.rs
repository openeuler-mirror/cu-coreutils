// src/commands/cut/mod.rs
mod args;
pub use args::CutArgs;
use utilslib::command::Command;
use utilslib::io::{BufferedInput, path_exists};
use std::error::Error;
use std::io::{BufRead, Write};
use std::process;

pub struct CutCommand;

impl Command for CutCommand {
    type Args = CutArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

fn validate_args(args: &CutArgs) -> Result<bool, Box<dyn Error>> { todo!() }

fn process_input<R: BufRead>(
    mut input: R,
    args: &CutArgs,
    delimiter: char,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> { todo!() }

fn process_fields_line(
    line: &str,
    args: &CutArgs,
    delimiter: char,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> { todo!() }

fn process_chars_line(
    line: &str,
    args: &CutArgs,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> { todo!() }

fn process_bytes_line(
    line: &str,
    args: &CutArgs,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> { todo!() }

fn process_byte_line(
    line: &[u8],
    args: &CutArgs,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> { todo!() }

fn parse_range_list(list: &str, max_len: usize) -> Result<Vec<std::ops::RangeInclusive<usize>>, Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;