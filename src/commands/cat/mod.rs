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
) -> Result<(), Box<dyn Error>> {
    let mut line_number = 1;
    let mut last_line_blank = false;
    
    for line in reader.lines() {
        let mut line = line?;
        
        if args.squeeze_blank {
            let is_blank = line.trim().is_empty();
            if is_blank && last_line_blank {
                continue;
            }
            last_line_blank = is_blank;
        }
        
        if args.show_tabs {
            line = line.replace('\t', "^I");
        }
        
        if args.show_ends {
            line.push('$');
        }
        
        if args.show_nonprinting {
            line = show_nonprinting(&line);
        }
        
        let prefix = if args.number_nonblank {
            if !line.trim().is_empty() {
                let num = format!("{:6}\t", line_number);
                line_number += 1;
                num
            } else {
                "      \t".to_string()
            }
        } else if args.number {
            let num = format!("{:6}\t", line_number);
            line_number += 1;
            num
        } else {
            String::new()
        };
        
        writeln!(writer, "{}{}", prefix, line)?;
    }
    
    Ok(())
}

fn show_nonprinting(input: &str) -> String {
    let mut result = String::new();
    for c in input.chars() {
        match c {
            '\x00'..='\x1F' => {
                if c == '\t' && !input.contains("^I") {
                    result.push(c);
                } else {
                    result.push('^');
                    result.push((c as u8 + 64) as char);
                }
            }
            '\x7F' => result.push_str("^?"),
            c if (c as u32) < 0x7F && c.is_ascii_graphic() => result.push(c),
            ' ' => result.push(' '),
            _ => {
                let escaped = c.escape_unicode().to_string();
                let code_point = escaped.trim_start_matches("\\u{").trim_end_matches('}');
                result.push_str(&format!("<U+{}>", code_point));
            }
        }
    }
    result
}



#[cfg(test)]
mod test;