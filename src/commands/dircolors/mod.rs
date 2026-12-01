// src/commands/dircolors/mod.rs
mod args;
pub use args::DircolorsArgs;
use utilslib::command::Command;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::collections::HashMap;

pub struct DircolorsCommand;

impl Command for DircolorsCommand {
    type Args = DircolorsArgs;

    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        if args.print_database {
            print_default_database();
            return Ok(());
        }

        let config = if let Some(file) = args.file {
            read_config_file(&file)?
        } else {
            find_and_read_config()?
        };

        let ls_colors = parse_config(&config);
        print_shell_export(&ls_colors, args.bourne_shell);

        Ok(())
    }
}

/// 查找并读取配置文件
fn find_and_read_config() -> Result<String, Box<dyn Error>> {
    // 1. 检查 ~/.dircolors
    if let Some(home) = dirs::home_dir() {
        let user_config = home.join(".dircolors");
        if user_config.exists() {
            return Ok(fs::read_to_string(user_config)?);
        }
    }

    // 2. 检查系统配置
    let system_configs = ["/etc/DIR_COLORS", "/etc/dircolors"];
    for path in system_configs.iter().map(PathBuf::from) {
        if path.exists() {
            return Ok(fs::read_to_string(path)?);
        }
    }

    // 3. 使用内置默认值
    Ok(DEFAULT_CONFIG.to_string())
}

/// 读取指定配置文件
fn read_config_file(path: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(path)?)
}

/// 解析配置文件内容
fn parse_config(config: &str) -> HashMap<String, String> {
    let mut colors = HashMap::new();
    
    for line in config.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some((key, value)) = line.split_once(char::is_whitespace) {
            colors.insert(key.to_string(), value.trim().to_string());
        }
    }
    
    colors
}

/// 打印适合shell eval的输出
fn print_shell_export(colors: &HashMap<String, String>, bourne_shell: bool) {
    let ls_colors = colors.iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join(":");
    
    if bourne_shell {
        println!("LS_COLORS='{}'; export LS_COLORS", ls_colors);
    } else {
        println!("export LS_COLORS='{}'", ls_colors);
    }
}

/// 打印默认数据库
fn print_default_database() {
    println!("# Default color setup for dircolors");
    println!("#");
    println!("DIR 01;34   # directory");
    println!("LINK 01;36  # symbolic link");
    println!("FIFO 40;33  # pipe");
    println!("SOCK 01;35  # socket");
    println!("DOOR 01;35  # door");
    println!("BLK 40;33;01  # block device driver");
    println!("CHR 40;33;01  # character device driver");
    println!("ORPHAN 40;31;01 # orphaned symlink");
    println!("EXEC 01;32  # executable");
    println!("*.tar 31    # tar archives");
    println!("*.gz 31     # gzip compressed");
    println!("*.zip 31    # zip archives");
    println!("*.png 35    # png images");
    println!("*.jpg 35    # jpeg images");
}

/// 内置默认配置
const DEFAULT_CONFIG: &str = r#"
# Default dircolors configuration
DIR 01;34
LINK 01;36
FIFO 40;33
SOCK 01;35
DOOR 01;35
BLK 40;33;01
CHR 40;33;01
ORPHAN 40;31;01
EXEC 01;32
*.tar 31
*.gz 31
*.zip 31
*.png 35
*.jpg 35
"#;

#[cfg(test)]
mod test;