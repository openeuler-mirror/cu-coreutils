mod args;
pub use args::{IdArgs, IdOutputFormat};
use utilslib::command::Command;
use utilslib::sys::user::{
    get_current_groups, get_user_by_name, get_user_by_uid,
    get_group_by_gid, get_primary_group
};
use std::error::Error;
use libc::{getuid, geteuid, getgid, getegid};

pub struct IdCommand;

impl Command for IdCommand {
    type Args = IdArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

#[cfg(test)]
mod test;