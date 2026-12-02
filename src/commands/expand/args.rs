// src/commands/expand/args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "expand",
    about = "Convert tabs to spaces",
    version = "1.0.0",
    allow_hyphen_values = true,
    override_usage = "expand [OPTION]... [FILE]..."
)]
pub struct ExpandArgs {
    /// Input files (use '-' for stdin)
    #[arg(value_name = "FILE")]
    pub files: Vec<String>,

    /// Tab stops (NUMBER, or comma-separated LIST)
    #[arg(short = 't', long = "tabs", value_name = "TABS", default_value = "8")]
    pub tabs: String,

    /// Do not convert tabs after non blanks
    #[arg(short = 'i', long = "initial")]
    pub initial: bool,
}