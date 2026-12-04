mod args;
pub use args::InstallArgs;

use utilslib::command::Command;
use utilslib::fs::utils::{set_permissions, change_owner, is_executable};
use std::error::Error;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::os::unix::fs::PermissionsExt;

pub struct InstallCommand;

impl Command for InstallCommand {
    type Args = InstallArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

fn install_file(
    source: &Path,
    target: &Path,
    args: &InstallArgs,
) -> Result<(), Box<dyn Error>> { todo!() }

fn create_directories(
    path: &Path,
    mode: Option<&str>,
    owner: &Option<String>,
    group: &Option<String>,
    verbose: bool,
) -> Result<(), Box<dyn Error>> { todo!() }

fn create_single_directory(
    path: &Path,
    mode: Option<&str>,
    owner: &Option<String>,
    group: &Option<String>,
    verbose: bool,
) -> Result<(), Box<dyn Error>> { todo!() }

fn copy_file(source: &Path, target: &Path) -> Result<(), Box<dyn Error>> { todo!() }

fn files_identical(file1: &Path, file2: &Path) -> Result<bool, Box<dyn Error>> { todo!() }

fn parse_owner_spec(spec: &str) -> Result<(Option<String>, Option<String>), Box<dyn Error>> { todo!() }

#[cfg(test)]
mod test;