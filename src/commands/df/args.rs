use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "df",
    about = "Report file system disk space usage",
    version = "1.0.0",
)]
pub struct DfArgs {
    /// Include dummy, duplicate and inaccessible file systems
    #[arg(short = 'a', long = "all")]
    pub all: bool,

    #[arg(short = 'h', long = "human-readable")]
    pub human: bool,
    
    /// Alias for --human-readable
    #[arg(short = 'H')]
    pub human_readable_alias: bool,

    #[arg(short = 'T', long = "print-type")]
    pub print_type: bool,

    #[arg(short = 'x', long = "exclude-type", value_name = "TYPE")]
    pub exclude_type: Option<String>,

    #[arg(value_name = "FILE|DEVICE")]
    pub files: Vec<String>,
}