use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "install",
    about = "Copy files and set attributes",
    version = "1.0.0",
)]
pub struct InstallArgs {
    /// All arguments (sources + target)
    #[arg(required_unless_present("directory"), value_name = "ARG", num_args = 1..)]
    pub args: Vec<String>,

    /// Set permission mode (as in chmod)
    #[arg(short = 'm', long = "mode", value_name = "MODE")]
    pub mode: Option<String>,

    /// Set ownership (user:group)
    #[arg(short = 'o', long = "owner", value_name = "OWNER")]
    pub owner: Option<String>,

    /// Set group ownership
    #[arg(short = 'g', long = "group", value_name = "GROUP")]
    pub group: Option<String>,

    /// Create directories as needed
    #[arg(short = 'd', long = "directory")]
    pub directory: bool,

    /// Do not overwrite existing files
    #[arg(short = 'C', long = "compare")]
    pub compare: bool,

    /// Create backup of existing files
    #[arg(short = 'b', long = "backup")]
    pub backup: bool,

    /// Backup suffix
    #[arg(long = "suffix", value_name = "SUFFIX", default_value = "~")]
    pub backup_suffix: String,

    /// Preserve timestamps
    #[arg(short = 'p', long = "preserve-timestamps")]
    pub preserve_timestamps: bool,

    /// Strip symbol tables
    #[arg(short = 's', long = "strip")]
    pub strip: bool,

    /// Verbose output
    #[arg(short = 'v', long = "verbose")]
    pub verbose: bool,
}

impl InstallArgs {
    /// 获取源文件列表（除最后一个参数外的所有参数）
    pub fn sources(&self) -> &[String] {
        if self.args.is_empty() {
            &[]
        } else {
            &self.args[..self.args.len() - 1]
        }
    }

    /// 获取目标路径（最后一个参数）
    pub fn target(&self) -> Option<&str> {
        self.args.last().map(|s| s.as_str())
    }
}