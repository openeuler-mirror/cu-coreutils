mod args;
pub use args::ChownArgs;
use utilslib::command::Command;
use utilslib::fs::{utils, metadata::FileMetadata};
use std::error::Error;
use std::path::{Path};
use std::fs;


pub struct ChownCommand;

impl Command for ChownCommand {
    type Args = ChownArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

/// 解析所有者/组字符串
fn parse_owner_group(
    spec: &str,
    reference: &Option<String>
) -> Result<(Option<String>, Option<String>), Box<dyn Error>> { todo!() }

/// 修改文件/目录所有者
fn change_ownership(
    path: &str,
    owner: Option<&str>,
    group: Option<&str>,
    args: &ChownArgs
) -> Result<(), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;