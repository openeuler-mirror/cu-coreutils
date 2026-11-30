mod args;
pub use args::CatArgs;
use utilslib::command::Command;
use std::error::Error;
use std::io::{self, Write, BufRead};
use utilslib::io::{BufferedInput, path_exists};

pub struct CatCommand;

impl Command for CatCommand {
    type Args = CatArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

fn process_file<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    args: &CatArgs,
) -> Result<(), Box<dyn Error>> { todo!() }

fn show_nonprinting(input: &str) -> String { todo!() }



#[cfg(test)]
mod test;