// src/commands/expand/mod.rs
mod args;
pub use args::ExpandArgs;
use utilslib::command::Command;
use utilslib::fs::file_utils::{TextProcessingConfig, expand_tabs};
use utilslib::io::{BufferedInput, path_exists};
use std::error::Error;
use std::io::{self, BufRead, Write};
use std::process;

pub struct ExpandCommand;

impl Command for ExpandCommand {
    type Args = ExpandArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let tab_stops = parse_tab_stops(&args.tabs)?;
        
        // 创建配置对象
        let config = TextProcessingConfig {
            tabs: tab_stops.clone(),
            initial_only: args.initial,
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
                    eprintln!("expand: {}: No such file or directory", file);
                    exit_status = 1;
                    continue;
                } else {
                    let input = BufferedInput::from_path_or_stdin(file)?;
                    process_input(input, &config, &mut buffer, &mut stdout)?;
                }
            }
        }

        if exit_status != 0 {
            process::exit(exit_status);
        }
        Ok(())
    }
}

/// 解析制表位设置（保持不变）
fn parse_tab_stops(tab_spec: &str) -> Result<Vec<usize>, Box<dyn Error>> {
    if tab_spec.contains(',') {
        tab_spec.split(',')
            .map(|s| s.trim().parse::<usize>().map_err(|e| e.into()))
            .collect()
    } else {
        let size = tab_spec.parse::<usize>()?;
        Ok(vec![size])
    }
}

/// 简化的处理输入函数
fn process_input<R: BufRead>(
    mut input: R,
    config: &TextProcessingConfig,
    buffer: &mut String,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let mut line = String::new();
    
    while input.read_line(&mut line)? > 0 {
        let expanded = expand_tabs(&line, config, buffer);
        write!(output, "{}", expanded)?;
        line.clear();
    }
    
    Ok(())
}

#[cfg(test)]
mod test;