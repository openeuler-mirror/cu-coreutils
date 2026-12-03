// src/commands/groups/mod.rs
mod args;
pub use args::GroupsArgs;
use utilslib::command::Command;
use utilslib::sys::user;
use std::error::Error;
use std::ffi::CString;
use libc::*;

// 获取指定用户的所有组
fn get_user_groups(username: &str) -> Result<Vec<user::Group>, Box<dyn Error>> {
    let user_info = user::get_user_by_name(username)?;
    
    // 获取用户所属的所有组ID
    unsafe {
        let mut ngroups: c_int = 0;
        // 第一次调用获取所需大小
        let result = getgrouplist(
            CString::new(username)?.as_ptr(),
            user_info.gid as gid_t,
            std::ptr::null_mut(),
            &mut ngroups
        );
        
        if result == -1 && ngroups == 0 {
            return Err("Failed to get group list size".into());
        }
        
        let mut gids = vec![0u32; ngroups as usize];
        // 第二次调用获取实际组ID
        let result = getgrouplist(
            CString::new(username)?.as_ptr(),
            user_info.gid as gid_t,
            gids.as_mut_ptr(),
            &mut ngroups
        );
        
        if result == -1 {
            return Err("Failed to get group list".into());
        }
        
        // 转换gid列表为组名列表
        let mut groups: Vec<user::Group> = Vec::new();
        for &gid in gids.iter().take(ngroups as usize) {
            groups.push(user::get_group_by_gid(gid)?);
        }
        
        // 按组名排序，与原生coreutils保持一致
        groups.sort_by(|a, b| a.name.cmp(&b.name));
        
        Ok(groups)
    }
}

pub struct GroupsCommand;

impl Command for GroupsCommand {
    type Args = GroupsArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}

#[cfg(test)]
mod test;