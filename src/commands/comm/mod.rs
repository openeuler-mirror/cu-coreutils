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
    ) -> Result<(), Box<dyn Error>> {
        let stdout = std::io::stdout();
        let mut handle = stdout.lock();

        let mut line1 = String::new();
        let mut line2 = String::new();
        let mut read1 = file1.read_line(&mut line1)?;
        let mut read2 = file2.read_line(&mut line2)?;

        while read1 > 0 || read2 > 0 {
            let cmp = match (read1, read2) {
                (0, _) => Ordering::Greater,
                (_, 0) => Ordering::Less,
                _ => line1.trim_end().cmp(line2.trim_end()),
            };

            match cmp {
                Ordering::Less => {
                    // Line only in file1
                    if !args.suppress_col1 {
                        writeln!(handle, "{}", line1.trim_end())?;
                    }
                    line1.clear();
                    read1 = file1.read_line(&mut line1)?;
                }
                Ordering::Greater => {
                    // Line only in file2
                    if !args.suppress_col2 {
                        writeln!(handle, "\t{}", line2.trim_end())?;
                    }
                    line2.clear();
                    read2 = file2.read_line(&mut line2)?;
                }
                Ordering::Equal => {
                    // Common line
                    if !args.suppress_col3 {
                        writeln!(handle, "\t\t{}", line1.trim_end())?;
                    }
                    line1.clear();
                    line2.clear();
                    read1 = file1.read_line(&mut line1)?;
                    read2 = file2.read_line(&mut line2)?;
                }
            }

            // Check sorted order if requested
            if args.check && cmp == Ordering::Greater {
                return Err(format!(
                    "File2 not sorted: '{}' > '{}'",
                    line2.trim_end(),
                    line1.trim_end()
                )
                .into());
            }
        }

        Ok(())
    }
}

impl Command for CommCommand {
    type Args = CommArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let mut input1 = BufferedInput::from_path_or_stdin(&args.file1)?;
        let mut input2 = BufferedInput::from_path_or_stdin(&args.file2)?;

        Self::compare_lines(&mut input1, &mut input2, &args)
    }
}

#[cfg(test)]
mod test;