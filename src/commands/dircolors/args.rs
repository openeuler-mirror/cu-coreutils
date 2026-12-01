// src/commands/dircolors/args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "dircolors",
    about = "Set the color scheme for ls-like commands",
    version = "1.0.0"
)]
pub struct DircolorsArgs {
    /// Print the default color scheme
    #[arg(short = 'p', long = "print-database")]
    pub print_database: bool,

    /// Use this file instead of ~/.dircolors or /etc/DIR_COLORS
    #[arg(short = 'b', long = "bourne-shell")]
    pub bourne_shell: bool,

    /// File to read configuration from
    #[arg(value_name = "FILE")]
    pub file: Option<String>,
}