// src/commands/fmt/mod.rs
mod args;
pub use args::FmtArgs;
use utilslib::command::Command;
use utilslib::fs::file_utils::{TextProcessingConfig, format_paragraph, calculate_indent, split_preserve_spaces};
use utilslib::io::{BufferedInput, path_exists};
use std::error::Error;
use std::io::{self, BufRead, Write};
use std::process;

pub struct FmtCommand;

impl Command for FmtCommand {
    type Args = FmtArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        // 创建配置对象
        let config = TextProcessingConfig {
            max_width: args.width,
            crown_margin: args.crown_margin,
            tagged_paragraph: args.tagged_paragraph,
            uniform_spacing: args.uniform_spacing,
            split_only: args.split_only,
            ..TextProcessingConfig::default()
        };

        let mut exit_status = 0;
        let stdout = io::stdout();
        let mut stdout = stdout.lock();
        let mut buffer = String::new(); // 重用缓冲区

        if args.files.is_empty() {
            process_input(
                BufferedInput::Stdin(io::BufReader::new(io::stdin())),
                &config,
                &mut buffer,
                &mut stdout
            )?;
        } else {
            for file in &args.files {
                if file == "-" {
                    process_input(
                        BufferedInput::Stdin(io::BufReader::new(io::stdin())),
                        &config,
                        &mut buffer,
                        &mut stdout
                    )?;
                } else if !path_exists(file) {
                    eprintln!("fmt: {}: No such file or directory", file);
                    exit_status = 1;
                    continue;
                } else {
                    let input = BufferedInput::from_path_or_stdin(file)?;
                    process_input(
                        input,
                        &config,
                        &mut buffer,
                        &mut stdout
                    )?;
                }
            }
        }

        if exit_status != 0 {
            process::exit(exit_status);
        }
        Ok(())
    }
}

/// 处理输入
fn process_input<R: BufRead>(
    mut input: R,
    config: &TextProcessingConfig,
    buffer: &mut String,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;