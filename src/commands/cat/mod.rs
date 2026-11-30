mod args;
pub use args::CatArgs;
use utilslib::command::Command;
use std::error::Error;
use std::io::{self, Write, BufRead};
use utilslib::io::{BufferedInput, path_exists};

pub struct CatCommand;

impl Command for CatCommand {
    type Args = CatArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        
        for filename in &args.files {
            // 使用 BufferedInput 替代手动创建 Box<dyn BufRead>
            if filename != "-" && !path_exists(filename) {
                eprintln!("cat: {}: No such file or directory", filename);
                continue;
            }

            let mut reader = BufferedInput::from_path_or_stdin(filename)?;
            process_file(&mut reader, &mut handle, &args)?;
        }
        
        Ok(())
    }
}

fn process_file<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    args: &CatArgs,
) -> Result<(), Box<dyn Error>> { todo!() }

fn show_nonprinting(input: &str) -> String { todo!() }



#[cfg(test)]
mod test;