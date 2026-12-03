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

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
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