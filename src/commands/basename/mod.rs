mod args;
pub use args::BasenameArgs;
use utilslib::command::Command;
use std::error::Error;
use std::path::Path;

pub struct BasenameCommand;

impl Command for BasenameCommand {
    type Args = BasenameArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        if args.multiple {
            // Handle multiple names (for -a option)
            for name in args.name.split_whitespace() {
                print_basename(name, args.suffix.as_deref())?;
            }
        } else {
            // Single name case
            print_basename(&args.name, args.suffix.as_deref())?;
        }
        Ok(())
    }
}

fn print_basename(name: &str, suffix: Option<&str>) -> Result<(), Box<dyn Error>> { todo!() }


#[cfg(test)]
mod test;