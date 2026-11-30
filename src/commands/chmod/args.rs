use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "chmod",
    about = "Change file modes/access permissions",
    version = "1.0.0",
)]
pub struct ChmodArgs {
    /// Change the permissions recursively
    #[arg(short = 'R', long)]
    pub recursive: bool,

    /// Numeric mode (e.g., 755)
    #[arg(value_name = "MODE", required = true)]
    pub numeric_mode: String,

    /// Files/directories to modify
    #[arg(required = true, value_name = "FILE")]
    pub files: Vec<String>,
}