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
) -> Result<(), Box<dyn Error>> {
    let mut current_paragraph = Vec::new();
    let mut in_paragraph = false;
    let mut first_line_indent = 0;
    let mut second_line_indent = 0;

    let mut line = String::new();
    while input.read_line(&mut line)? > 0 {
        let trimmed_line = line.trim_end();

        if trimmed_line.is_empty() {
            // 空行表示段落结束
            if !current_paragraph.is_empty() {
                let formatted = format_paragraph(
                    &current_paragraph,
                    config,
                    first_line_indent,
                    second_line_indent,
                    buffer
                );
                writeln!(output, "{}", formatted)?;
                current_paragraph.clear();
            }
            writeln!(output)?; // 输出空行
            in_paragraph = false;
        } else {
            if !in_paragraph {
                // 新段落开始
                first_line_indent = calculate_indent(trimmed_line);
                in_paragraph = true;
            } else if config.crown_margin && second_line_indent == 0 {
                second_line_indent = calculate_indent(trimmed_line);
            }

            let words = split_preserve_spaces(trimmed_line);
            current_paragraph.extend(words);
        }

        line.clear();
    }

    // 处理最后一个段落
    if !current_paragraph.is_empty() {
        let formatted = format_paragraph(
            &current_paragraph,
            config,
            first_line_indent,
            second_line_indent,
            buffer
        );
        writeln!(output, "{}", formatted)?;
    }

    Ok(())
}

#[cfg(test)]
mod test;