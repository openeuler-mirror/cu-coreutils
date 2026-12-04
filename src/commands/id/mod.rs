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
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let user_info = if let Some(username) = &args.username {
            // 查询指定用户信息
            let user = get_user_by_name(username)?;
            let primary_group = get_primary_group(username)?;
            (user, primary_group)
        } else {
            // 查询当前用户信息
            let uid = if args.real { unsafe { getuid() } } else { unsafe { geteuid() } };
            let gid = if args.real { unsafe { getgid() } } else { unsafe { getegid() } };
            
            let user = get_user_by_uid(uid)?;
            let group = get_group_by_gid(gid)?;
            (user, group)
        };

        let groups = get_current_groups()?;

        // 根据参数选择输出格式
        if args.user {
            println!("{}", user_info.0.uid);
        } else if args.group {
            println!("{}", user_info.1.gid);
        } else if args.groups {
            let gids: Vec<String> = groups.iter()
                .map(|g| if args.name { g.name.clone() } else { g.gid.to_string() })
                .collect();
            println!("{}", gids.join(" "));
        } else {
            // 默认完整输出
            let format = if args.human {
                "human"
            } else if let Some(fmt) = args.format {
                match fmt {
                    IdOutputFormat::User => "user",
                    IdOutputFormat::Group => "group",
                    IdOutputFormat::EffectiveUser => "euser",
                    IdOutputFormat::EffectiveGroup => "egroup",
                    IdOutputFormat::Human => "human",
                    IdOutputFormat::Name => "name",
                }
            } else {
                "default"
            };

            match format {
                "human" | "default" => {
                    println!("uid={}({}) gid={}({}) groups={}",
                        user_info.0.uid, user_info.0.name,
                        user_info.1.gid, user_info.1.name,
                        groups.iter()
                            .map(|g| format!("{}({})", g.gid, g.name))
                            .collect::<Vec<_>>()
                            .join(",")
                    );
                },
                "name" => {
                    println!("uid={} gid={} groups={}",
                        user_info.0.name,
                        user_info.1.name,
                        groups.iter()
                            .map(|g| g.name.clone())
                            .collect::<Vec<_>>()
                            .join(" ")
                    );
                },
                _ => {
                    println!("uid={} gid={} groups={}",
                        user_info.0.uid,
                        user_info.1.gid,
                        groups.iter()
                            .map(|g| g.gid.to_string())
                            .collect::<Vec<_>>()
                            .join(" ")
                    );
                }
            }
        
        }

        Ok(())
    }
}

#[cfg(test)]
mod test;