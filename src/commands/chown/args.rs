use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "chown",
    about = "Change file owner and/or group",
    version = "1.0.0",
    // 强制正确的参数顺序
    override_usage = "chown [OPTIONS] <OWNER>[:<GROUP>] <FILE>...\n       chown [OPTIONS] :<GROUP> <FILE>..."
)]
pub struct ChownArgs {
    /// Change files and directories recursively
    #[arg(short = 'R', long)]
    pub recursive: bool,

    /// Reference file to get owner/group from
    #[arg(short = 'r', long, value_name = "FILE")]
    pub reference: Option<String>,

    /// Suppress error messages
    #[arg(short = 'f', long)]
    pub silent: bool,

    /// Verbose output
    #[arg(short = 'v', long)]
    pub verbose: bool,

    /// Owner and/or group specification (format: [user][:group])
    #[arg(value_name = "OWNER[:GROUP]")]
    pub owner_group: String,

    /// Files/directories to modify
    #[arg(required = true, value_name = "FILE")]
    pub files: Vec<String>,
}