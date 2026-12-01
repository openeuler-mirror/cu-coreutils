mod args;
pub use args::DirArgs;
use utilslib::command::Command;
mod display;
use display::{display_entry, sort_entries};
use std::error::Error;
use std::path::Path;

pub struct DirCommand;

impl Command for DirCommand {
    type Args = DirArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        list_directory(&args.path, &args)?;
        Ok(())
    }
}

fn list_directory(path: &str, args: &DirArgs) -> Result<(), Box<dyn Error>> {
    let dir_path = Path::new(path);

    if args.directory {
        display_entry(dir_path, args, true)?;
        println!();
    } else if dir_path.is_dir() {
        if args.recursive {
            println!("\n{}:", dir_path.display());
        }
        
        let entries = std::fs::read_dir(dir_path)?;
        let mut entries: Vec<_> = entries.collect::<Result<Vec<_>, _>>()?;
        
        sort_entries(&mut entries, args);
        
        let entry_count = entries.len();
        for (i, entry) in entries.iter().enumerate() {
            let is_last = i == entry_count - 1;
            display_entry(&entry.path(), args, is_last)?;
            
            if args.recursive && entry.path().is_dir() {
                list_directory(&entry.path().to_string_lossy(), args)?;
            }
        }
        
        if !args.long && entry_count > 0 {
            println!();
        }
    } else {
        display_entry(dir_path, args, true)?;
        println!();
    }
    
    Ok(())
}

#[cfg(test)]
mod test;