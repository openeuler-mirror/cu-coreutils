// src/commands/dir/args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "dir",
    about = "List directory contents in directory format",
    version = "1.0.0",
    allow_hyphen_values = true,
    //disable_help_flag = true,
)]
pub struct DirArgs {
    /// 目标路径（默认当前目录）
    #[arg(default_value = ".", value_name = "PATH")]
    pub path: String,

    // /// 目标路径（必须作为最后一个参数）
    // #[arg(required = false, default_value = ".", value_name = "PATH")]
    // pub path: PathBuf,  // 使用 PathBuf 更专业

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
    #[arg(short = 'H', long = "human-readable", requires = "long")]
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
}