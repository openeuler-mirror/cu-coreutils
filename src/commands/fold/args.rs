// src/commands/fold/args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "fold",
    about = "Wrap each input line to fit in specified width",
    version = "1.0.0",
    allow_hyphen_values = true,
    override_usage = "fold [OPTION]... [FILE]..."
)]
pub struct FoldArgs {
    /// Input files (use '-' for stdin)
    #[arg(value_name = "FILE")]
    pub files: Vec<String>,

    /// Maximum line width (default: 80)
    #[arg(short = 'w', long = "width", value_name = "WIDTH", default_value = "80")]
    pub width: usize,

    /// Count bytes instead of columns
    #[arg(short = 'b', long = "bytes")]
    pub bytes: bool,

    /// Break at spaces
    #[arg(short = 's', long = "spaces")]
    pub spaces: bool,
}