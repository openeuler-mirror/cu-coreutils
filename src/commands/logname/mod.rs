mod args;
pub use args::LognameArgs;
use utilslib::command::Command;
use std::error::Error;
use std::io::{self, Write};
use utilslib::sys::user;
use utilslib::env;

pub struct LognameCommand;

impl Command for LognameCommand {
    type Args = LognameArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let _args = args;
        let username = get_login_name()?;
        
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        writeln!(handle, "{}", username)?;
        
        Ok(())
    }
}

fn get_login_name() -> Result<String, Box<dyn Error>> {
    // 1. 检查环境变量（使用env.rs提供的功能）
    let env_vars = env::current_env();
    if let Some(name) = env_vars.get("LOGNAME") {
        if !name.is_empty() {
            return Ok(name.to_string_lossy().into_owned());
        }
    }

    // 2. 检查标准环境变量（兼容更多系统）
    for var in &["USER", "USERNAME"] {
        if let Some(name) = env_vars.get(*var) {
            if !name.is_empty() {
                return Ok(name.to_string_lossy().into_owned());
            }
        }
    }

    // 3. 回退到系统调用（使用user.rs的功能）
    let uid = unsafe { libc::getuid() };
    let user = user::get_user_by_uid(uid)
        .map_err(|e| format!("logname: no login name: {}", e))?;

    // 4. 最后验证用户是否有活跃会话（使用user.rs的会话功能）
    if !user::has_active_session(uid)? {
        eprintln!("logname: no active session for user {}", user.name);
    }

    Ok(user.name)
}


#[cfg(test)]
mod test;