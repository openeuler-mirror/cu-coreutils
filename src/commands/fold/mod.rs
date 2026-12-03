// src/commands/fold/mod.rs
mod args;
pub use args::FoldArgs;
use utilslib::command::Command;
use utilslib::io::{BufferedInput, path_exists};
use utilslib::fs::file_utils::{TextProcessingConfig, process_text, fold_line, visual_width};
use std::error::Error;
use std::io::{self, BufRead, Write};
use std::process;

pub struct FoldCommand;

impl Command for FoldCommand {
    type Args = FoldArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let config = TextProcessingConfig {
            max_width: args.width,
            tab_size: 8, // fold 默认制表符大小
            break_words: !args.spaces, // 如果不在空格处折断，就允许折断单词
            preserve_spaces: true,
            initial_only: false,
            tabs: Vec::new(), // tabs 字段应为 Vec<usize> 类型，初始化为空向量
            crown_margin: false,
            tagged_paragraph: false,
            uniform_spacing: false,
            split_only: false,
        };

        let mut exit_status = 0;
        let stdout = io::stdout();
        let mut stdout = stdout.lock();

        if args.files.is_empty() {
            // 从 stdin 读取
            process_input(
                BufferedInput::Stdin(std::io::BufReader::new(io::stdin())),
                &config,
                args.bytes,
                args.spaces,
                &mut stdout
            )?;
        } else {
            for file in &args.files {
                if file == "-" {
                    process_input(
                        BufferedInput::Stdin(std::io::BufReader::new(io::stdin())),
                        &config,
                        args.bytes,
                        args.spaces,
                        &mut stdout
                    )?;
                } else if !path_exists(file) {
                    eprintln!("fold: {}: No such file or directory", file);
                    exit_status = 1;
                    continue;
                } else {
                    let input = BufferedInput::from_path_or_stdin(file)?;
                    process_input(
                        input,
                        &config,
                        args.bytes,
                        args.spaces,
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
    input: R,
    config: &TextProcessingConfig,
    count_bytes: bool,
    break_at_spaces: bool,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    if count_bytes {
        // 字节模式：简单按字节数折叠
        process_bytes(input, config.max_width, output)
    } else if break_at_spaces {
        // 在空格处折断
        process_with_spaces(input, config, output)
    } else {
        // 默认模式：使用共享的 fold_line 函数
        Ok(process_text(input, output, config, fold_line)?)
    }
}

/// 字节模式处理：按字节数而不是显示宽度折叠
fn process_bytes<R: BufRead>(
    mut input: R,
    max_bytes: usize,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let mut line = String::new();
    
    while input.read_line(&mut line)? > 0 {
        let mut remaining = line.as_str();
        
        while remaining.len() > max_bytes {
            let (chunk, rest) = remaining.split_at(max_bytes);
            writeln!(output, "{}", chunk)?;
            remaining = rest;
        }
        
        if !remaining.is_empty() {
            write!(output, "{}", remaining)?;
        }
        
        line.clear();
    }
    
    Ok(())
}

/// 在空格处折断的处理
fn process_with_spaces<R: BufRead>(
    mut input: R,
    config: &TextProcessingConfig,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let mut line = String::new();
    
    while input.read_line(&mut line)? > 0 {
        let folded = fold_with_spaces(&line, config.max_width, config.tab_size);
        write!(output, "{}", folded)?;
        line.clear();
    }
    
    Ok(())
}

/// 在空格处折断的折叠实现
fn fold_with_spaces(line: &str, max_width: usize, tab_size: usize) -> String { todo!() }

#[cfg(test)]
mod test;