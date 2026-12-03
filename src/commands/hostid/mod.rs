mod args;
pub use args::HostidArgs;
use utilslib::command::Command;
use utilslib::sys::sysinfo::full_hostname;
use std::error::Error;

pub struct HostidCommand;

// src/commands/hostid/mod.rs
impl Command for HostidCommand {
    type Args = HostidArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        // 使用 _args 表示我们明确知道参数可能未被使用
            let _args = args; // 消解警告
        #[cfg(unix)] {
            let hostid = utilslib::sys::sysinfo::system_hostid()
                .unwrap_or_else(|_| {
                    // 用主机名哈希
                    full_hostname()
                        .map(|n| hash_string(&n))
                        .unwrap_or(0xdeadbeef)
                });

            println!("{:08x}", hostid); // 严格匹配GNU的8位十六进制格式
        }
        
        #[cfg(not(unix))] {
            println!("{:08x}", 0xdeadbeef);
        }
        Ok(())
    }
}

// 辅助函数：保持哈希一致性
fn hash_string(s: &str) -> u32 {
    s.bytes().fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32))
}

#[cfg(test)]
mod test;