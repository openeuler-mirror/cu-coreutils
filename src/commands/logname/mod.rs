mod args;
pub use args::LognameArgs;
use utilslib::command::Command;
use std::error::Error;
use std::io::{self, Write};
use utilslib::sys::user;
use utilslib::env;

pub struct LognameCommand;

impl Command for LognameCommand {
    type Args = LognameArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let _args = args;
        let username = get_login_name()?;
        
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        writeln!(handle, "{}", username)?;
        
        Ok(())
    }
}

fn get_login_name() -> Result<String, Box<dyn Error>> { todo!() }


#[cfg(test)]
mod test;