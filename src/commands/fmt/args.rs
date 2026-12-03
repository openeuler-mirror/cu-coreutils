// src/commands/fmt/args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "fmt",
    about = "Simple optimal text formatter",
    version = "1.0.0",
    allow_hyphen_values = true,
    override_usage = "fmt [OPTION]... [FILE]..."
)]
pub struct FmtArgs {
    /// Input files (use '-' for stdin)
    #[arg(value_name = "FILE")]
    pub files: Vec<String>,

    /// Maximum line width (default: 75)
    #[arg(short = 'w', long = "width", value_name = "WIDTH", default_value = "75")]
    pub width: usize,

    /// Split lines only at spaces
    #[arg(short = 's', long = "split-only")]
    pub split_only: bool,

    /// Crown margin: preserve indentation of first two lines
    #[arg(short = 'c', long = "crown-margin")]
    pub crown_margin: bool,

    /// Tagged paragraph: like -c, but don't indent first line
    #[arg(short = 't', long = "tagged-paragraph")]
    pub tagged_paragraph: bool,

    /// Uniform spacing: one space between words, two after sentences
    #[arg(short = 'u', long = "uniform-spacing")]
    pub uniform_spacing: bool,
}