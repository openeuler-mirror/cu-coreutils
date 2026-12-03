mod args;
pub use args::HeadArgs;
use utilslib::command::Command;
use utilslib::io::InputSource;
use std::error::Error;
use std::io::{self, Write, Read};

/// GNU兼容的head命令实现
pub struct HeadCommand;

impl Command for HeadCommand {
    type Args = HeadArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let multiple_files = args.files.len() > 1;
        
        for (i, filename) in args.files.iter().enumerate() {
            let mut source = InputSource::from_path_or_stdin(filename)?;
            
            // 打印文件头（符合GNU风格）
            if !args.quiet && (multiple_files || args.verbose) {
                if i > 0 { println!(); }
                println!("==> {} <==", filename);
            }

            // 根据参数选择处理模式
            match args.bytes {
                Some(bytes) => head_by_bytes(&mut source, bytes)?,
                None => head_by_lines(&mut source, args.lines)?,
            }
        }
        Ok(())
    }
}

fn head_by_bytes(source: &mut InputSource, bytes: usize) -> io::Result<()> {
    let mut buf = vec![0u8; bytes];
    let n = source.read(&mut buf)?;
    io::stdout().write_all(&buf[..n])?;
    Ok(())
}

fn head_by_lines(source: &mut InputSource, lines: usize) -> io::Result<()> {
    let mut line_count = 0;
    let mut line_buf = Vec::new();
    let mut byte_buf = [0u8; 8192];

    while line_count < lines {
        let n = source.read(&mut byte_buf)?;
        if n == 0 { break; }

        for &byte in &byte_buf[..n] {
            line_buf.push(byte);
            if byte == b'\n' {
                io::stdout().write_all(&line_buf)?;
                line_buf.clear();
                line_count += 1;
                if line_count >= lines { break; }
            }
        }
    }

    // 处理最后不完整的行
    if !line_buf.is_empty() && line_count < lines {
        io::stdout().write_all(&line_buf)?;
    }
    Ok(())
}

#[cfg(test)]
mod test;