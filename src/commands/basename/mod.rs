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

fn print_basename(name: &str, suffix: Option<&str>) -> Result<(), Box<dyn Error>> {
    let path = Path::new(name);
    let mut base = path.file_name()
        .ok_or_else(|| format!("invalid path: {}", name))?
        .to_string_lossy()
        .into_owned();
    
    // Remove suffix if specified and matches
    if let Some(suffix) = suffix {
        if base.ends_with(suffix) {
            base.truncate(base.len() - suffix.len());
        }
    }
    
    println!("{}", base);
    Ok(())
}


#[cfg(test)]
mod test;