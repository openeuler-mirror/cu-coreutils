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

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

/// 处理输入
fn process_input<R: BufRead>(
    input: R,
    config: &TextProcessingConfig,
    count_bytes: bool,
    break_at_spaces: bool,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> { todo!() }

/// 字节模式处理：按字节数而不是显示宽度折叠
fn process_bytes<R: BufRead>(
    mut input: R,
    max_bytes: usize,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> { todo!() }

/// 在空格处折断的处理
fn process_with_spaces<R: BufRead>(
    mut input: R,
    config: &TextProcessingConfig,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> { todo!() }

/// 在空格处折断的折叠实现
fn fold_with_spaces(line: &str, max_width: usize, tab_size: usize) -> String { todo!() }

#[cfg(test)]
mod test;