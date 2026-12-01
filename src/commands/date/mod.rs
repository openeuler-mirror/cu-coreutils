mod args;
pub use args::DateArgs;
use utilslib::command::Command;
use chrono::{Local, Datelike};
use std::error::Error;
use std::process::Command as StdCommand;

pub struct DateCommand;

impl Command for DateCommand {
    type Args = DateArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        if let Some(date_str) = args.set {
            // 设置系统时间 (需要root权限)
            set_system_date(&date_str)?;
        } else {
            // 显示当前时间
            display_date(&args)?;
        }
        
        Ok(())
    }
}

fn display_date(args: &DateArgs) -> Result<(), Box<dyn Error>> {
    let now = Local::now();
    
    let date_str = if args.rfc2822 {
        // RFC 2822 格式 (例如: "Fri, 12 May 2023 14:30:45 +0800")
        now.to_rfc2822()
    } else if args.iso8601 {
        // ISO 8601 格式 (例如: "2023-05-12T14:30:45+08:00")
        now.to_rfc3339()
    } else if let Some(ref fmt) = args.format {
        // 自定义格式
        now.format(fmt).to_string()
    } else {
        // 根据LANG环境变量选择默认格式，以匹配系统默认行为
        match std::env::var("LANG") {
            Ok(lang) if lang.contains("zh") => {
                // 中文环境格式 (例如: "2023年 05月 12日 星期五 14:30:45 CST")
                // 手动替换时区为CST并处理中文星期显示
                let date_str = now.format("%Y年 %m月 %d日 %A %H:%M:%S").to_string();
                // 替换英文星期为中文
                let date_str = date_str
                    .replace("Monday", "星期一")
                    .replace("Tuesday", "星期二")
                    .replace("Wednesday", "星期三")
                    .replace("Thursday", "星期四")
                    .replace("Friday", "星期五")
                    .replace("Saturday", "星期六")
                    .replace("Sunday", "星期日");
                format!("{} CST", date_str)
            },
            _ => {
                // 英文环境格式 (例如: "Fri May 12 02:30:45 PM CST 2023")
                // 手动替换时区为CST，并确保年份在最后
                let date_str = now.format("%a %b %e %I:%M:%S %p").to_string();
                format!("{} CST {}", date_str, now.year())
            }
        }
    };
    
    println!("{}", date_str);
    Ok(())
}

fn set_system_date(date_str: &str) -> Result<(), Box<dyn Error>> {
    #[cfg(target_os = "linux")]
    let status = StdCommand::new("date")
        .arg("-s")
        .arg(date_str)
        .status()?;
    
    if !status.success() {
        return Err("Failed to set system date".into());
    }
    
    Ok(())
}

#[cfg(test)]
mod test;