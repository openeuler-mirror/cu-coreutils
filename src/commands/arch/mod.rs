mod args;
pub use args::ArchArgs;
use utilslib::command::Command;
use std::error::Error;

pub struct ArchCommand;

impl Command for ArchCommand {
    type Args = ArchArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        // Handle list flag
        if args.list {
            print_known_architectures();
            return Ok(());
        }

        // Handle build flag
        if args.build {
            print_build_architecture();
            return Ok(());
        }

        // Default behavior: print current machine architecture
        print_current_architecture();
        
        Ok(())
    }
}

/// Print the current machine architecture
fn print_current_architecture() { todo!() }

/// Print the build architecture (architecture the tool was built for)
fn print_build_architecture() { todo!() }

/// Print all known architectures
fn print_known_architectures() { todo!() }


#[cfg(test)]
mod test;