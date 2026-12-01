mod args;
pub use args::DfArgs;
use utilslib::command::Command;
use utilslib::fs::{usage, utils};
use utilslib::sys::mount;
use std::error::Error;
use std::path::Path;

pub struct DfCommand;

impl Command for DfCommand {
    type Args = DfArgs;
    
    fn execute(mut args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

/// 打印表头
fn print_header(args: &DfArgs) { todo!() }

/// 打印可访问挂载点的信息
fn print_mount_info(
    mount: &mount::MountInfo, 
    usage: &usage::FilesystemUsage, 
    args: &DfArgs
) { todo!() }

/// 打印无法访问的挂载点信息
fn print_unaccessible_mount(mount: &mount::MountInfo, args: &DfArgs) { todo!() }

#[cfg(test)]
mod test;