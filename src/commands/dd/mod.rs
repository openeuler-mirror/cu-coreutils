// mod.rs
mod args;
pub use args::DdArgs;
use utilslib::command::Command;
use std::error::Error;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write, Seek, SeekFrom};
use std::collections::HashMap;

pub struct DdCommand;

impl Command for DdCommand {
    type Args = DdArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

/// 解析 dd 命令的 key=value 格式参数
fn parse_dd_operands(operands: &[String]) -> Result<HashMap<String, String>, Box<dyn Error>> { todo!() }

/// Parse size with suffix multipliers (c=1, w=2, b=512, K=1024, etc.)
fn parse_size(size_str: &str) -> Result<u64, Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;