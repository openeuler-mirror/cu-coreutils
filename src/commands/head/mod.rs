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

fn head_by_lines(source: &mut InputSource, lines: usize) -> io::Result<()> { todo!() }

#[cfg(test)]
mod test;