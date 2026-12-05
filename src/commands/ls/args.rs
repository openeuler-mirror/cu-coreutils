// src/commands/ls/args.rs
use clap::Parser;
use std::str::FromStr;

// 颜色模式枚举
#[derive(Debug, PartialEq, Eq)]
#[derive(Clone)]
pub enum ColorMode {
    Auto,
    Always,
    Never,
}

// 实现FromStr trait以便clap可以解析颜色模式
impl FromStr for ColorMode {
    type Err = String;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "auto" => Ok(ColorMode::Auto),
            "always" => Ok(ColorMode::Always),
            "never" => Ok(ColorMode::Never),
            _ => Err(format!("Invalid color mode: {}. Must be one of: auto, always, never", s)),
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "ls",
    about = "List directory contents",
    version = "1.0.0",
    disable_help_flag = true,  // 禁用自动 --help 的 -h 简写
    allow_hyphen_values = true  // 允许路径以 '-' 开头
)]
pub struct LsArgs {
    /// 目标路径（默认当前目录）
    #[arg(default_values_t = [String::from(".")], value_name = "PATH")]
    pub path: Vec<String>,

    /// List all files (including hidden)
    #[arg(short = 'a', long)]
    pub all: bool,

    /// Use long listing format
    #[arg(short = 'l', long)]
    pub long: bool,

    /// Sort by modification time (newest first)
    #[arg(short = 't', long)]
    pub time: bool,

    /// Reverse order while sorting
    #[arg(short = 'r', long)]
    pub reverse: bool,

    /// List directories themselves, not their contents
    #[arg(short = 'd', long)]
    pub directory: bool,

    /// Recursively list subdirectories
    #[arg(short = 'R', long)]
    pub recursive: bool,

    /// Show file sizes in human-readable format (e.g., KB, MB) (requires -l)
    #[arg(short = 'h', long = "human-readable", requires = "long")]
    pub human_readable: bool,

    /// Show inode number of each file
    #[arg(short = 'i', long = "inode")]
    pub inode: bool,

    /// Sort by file size (largest first)
    #[arg(short = 'S', long = "size")]
    pub size: bool,

    /// Sort by file extension
    #[arg(short = 'X', long = "sort=extension")]
    pub sort_extension: bool,

    /// Control whether to use color for file names
    /// auto: use color if the output is a terminal
    /// always: always use color
    /// never: never use color
    #[arg(long = "color", default_value = "never", value_parser = ColorMode::from_str)]
    pub color: ColorMode,
    
    /// Print help information
    #[arg(long = "help")]
    pub help: bool,
 }