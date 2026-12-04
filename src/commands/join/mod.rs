mod args;
pub use args::JoinArgs;

use utilslib::command::Command;
use utilslib::io::BufferedInput;
use std::error::Error;
use std::io::{self, BufRead, Write};
use std::collections::HashMap;

pub struct JoinCommand;

impl Command for JoinCommand {
    type Args = JoinArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

/// 按分隔符分割字段
fn split_fields(line: &str, separator: char) -> Vec<String> { todo!() }

/// 根据格式字符串格式化输出
fn format_output(format: &str, fields1: &[String], fields2: &[String], separator: char, empty: bool) -> String { todo!() }

/// 连接字段为字符串
fn join_fields(fields: &[String], separator: char) -> String { todo!() }

#[cfg(test)]
mod test;
