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

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        if !validate_args(&args)? {
            process::exit(1);
        }

        let delimiter = if args.delimiter.len() == 1 {
            args.delimiter.chars().next().unwrap()
        } else {
            eprintln!("cut: the delimiter must be a single character");
            process::exit(1);
        };

        let mut exit_status = 0;
        let stdout = std::io::stdout();
        let mut stdout = stdout.lock();

        if args.files.is_empty() {
            process_input(BufferedInput::Stdin(std::io::BufReader::new(std::io::stdin())), &args, delimiter, &mut stdout)?;
        } else {
            for file in &args.files {
                if file == "-" {
                    process_input(BufferedInput::Stdin(std::io::BufReader::new(std::io::stdin())), &args, delimiter, &mut stdout)?;
                } else if !path_exists(file) {
                    eprintln!("cut: {}: No such file or directory", file);
                    exit_status = 1;
                    continue;
                } else {
                    let input = BufferedInput::from_path_or_stdin(file)?;
                    process_input(input, &args, delimiter, &mut stdout)?;
                }
            }
        }

        if exit_status != 0 {
            process::exit(exit_status);
        }
        Ok(())
    }
}

fn validate_args(args: &CutArgs) -> Result<bool, Box<dyn Error>> {
    let mut valid = true;
    
    // Check that only one of -b, -c, or -f is specified
    let mut modes = 0;
    if args.bytes.is_some() { modes += 1; }
    if args.chars.is_some() { modes += 1; }
    if args.fields.is_some() { modes += 1; }
    
    if modes == 0 {
        eprintln!("cut: you must specify a list of bytes, characters, or fields");
        valid = false;
    } else if modes > 1 {
        eprintln!("cut: only one type of list may be specified");
        valid = false;
    }
    
    Ok(valid)
}

fn process_input<R: BufRead>(
    mut input: R,
    args: &CutArgs,
    delimiter: char,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let line_terminator = if args.zero_terminated { b'\0' } else { b'\n' };
    
    let mut line = Vec::new();
    loop {
        line.clear();
        let bytes_read = input.read_until(line_terminator, &mut line)?;
        if bytes_read == 0 {
            break;
        }
        
        // Remove terminator (we'll add it back later)
        let terminator_len = if line.ends_with(&[line_terminator]) { 1 } else { 0 };
        let line_len = line.len() - terminator_len;
        let line_str = match std::str::from_utf8(&line[..line_len]) {
            Ok(s) => s,
            Err(_) => {
                // Handle non-UTF8 input for byte mode
                if args.bytes.is_some() {
                    process_byte_line(&line[..line_len], args, output)?;
                    if terminator_len > 0 {
                        output.write_all(&[line_terminator])?;
                    }
                    continue;
                }
                return Err("cut: invalid UTF-8 data".into());
            }
        };
        
        if args.fields.is_some() {
            process_fields_line(line_str, args, delimiter, output)?;
        } else if args.chars.is_some() {
            process_chars_line(line_str, args, output)?;
        } else if args.bytes.is_some() {
            process_bytes_line(line_str, args, output)?;
        }
        
        if terminator_len > 0 {
            output.write_all(&[line_terminator])?;
        }
    }
    
    Ok(())
}

fn process_fields_line(
    line: &str,
    args: &CutArgs,
    delimiter: char,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let fields: Vec<&str> = line.split(delimiter).collect();
    
    if fields.len() == 1 && args.only_delimited {
        return Ok(());
    }
    
    let ranges = parse_range_list(args.fields.as_ref().unwrap(), fields.len())?;
    let mut first = true;
    
    for range in ranges {
        for i in range.clone() {
            if i > 0 && i <= fields.len() {
                if !first {
                    write!(output, "{}", delimiter)?;
                }
                write!(output, "{}", fields[i - 1])?;
                first = false;
            }
        }
    }
    
    Ok(())
}

fn process_chars_line(
    line: &str,
    args: &CutArgs,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let chars: Vec<char> = line.chars().collect();
    let ranges = parse_range_list(args.chars.as_ref().unwrap(), chars.len())?;
    
    for range in ranges {
        for i in range.clone() {
            if i > 0 && i <= chars.len() {
                write!(output, "{}", chars[i - 1])?;
            }
        }
    }
    
    Ok(())
}

fn process_bytes_line(
    line: &str,
    args: &CutArgs,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let bytes = line.as_bytes();
    let ranges = parse_range_list(args.bytes.as_ref().unwrap(), bytes.len())?;
    
    for range in ranges {
        for i in range.clone() {
            if i > 0 && i <= bytes.len() {
                output.write_all(&[bytes[i - 1]])?;
            }
        }
    }
    
    Ok(())
}

fn process_byte_line(
    line: &[u8],
    args: &CutArgs,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let ranges = parse_range_list(args.bytes.as_ref().unwrap(), line.len())?;
    
    for range in ranges {
        for i in range.clone() {
            if i > 0 && i <= line.len() {
                output.write_all(&[line[i - 1]])?;
            }
        }
    }
    
    Ok(())
}

fn parse_range_list(list: &str, max_len: usize) -> Result<Vec<std::ops::RangeInclusive<usize>>, Box<dyn Error>> {
    let mut ranges = Vec::new();
    
    for part in list.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        
        let range = if let Some((start_str, end_str)) = part.split_once('-') {
            let start = if start_str.is_empty() {
                1
            } else {
                start_str.parse::<usize>()?
            };
            
            let end = if end_str.is_empty() {
                max_len
            } else {
                end_str.parse::<usize>()?
            };
            
            start..=end
        } else {
            let val = part.parse::<usize>()?;
            val..=val
        };
        
        ranges.push(range);
    }
    
    Ok(ranges)
}

#[cfg(test)]
mod test;