mod args;
pub use args::DateArgs;
use utilslib::command::Command;
use chrono::{Local, Datelike};
use std::error::Error;
use std::process::Command as StdCommand;

pub struct DateCommand;

impl Command for DateCommand {
    type Args = DateArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

fn display_date(args: &DateArgs) -> Result<(), Box<dyn Error>> { todo!() }

fn set_system_date(date_str: &str) -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;