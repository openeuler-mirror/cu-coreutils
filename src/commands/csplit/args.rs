use clap::Parser;
#[derive(Parser, Debug)]
#[command(
    name = "csplit",
    verbatim_doc_comment,
    about = "Split a file into context-determined pieces",
    version = "1.0.0",
    after_help = r#"
EXAMPLES:
  csplit input.txt '/PATTERN/' '{5}'    # Split at 5th occurrence
  csplit log.txt '%ERROR%' -n 4 -f seg # 4-digit output names
"#
)]
pub struct CsplitArgs {
    /// Input file (use '-' for stdin)
    #[arg(value_name = "FILE")]
    pub file: String,

    /// Output filename prefix
    #[arg(short = 'f', long, default_value = "xx")]
    pub prefix: String,

    /// Number of digits in output names (default: 2)
    #[arg(short = 'n', long, default_value_t = 2)]
    pub digits: u8,

    /// Keep output files on error
    #[arg(short = 'k', long)]
    pub keep: bool,

    /// Suppress size statistics
    #[arg(short = 's', long)]
    pub silent: bool,

    /// Skip zero-length output files
    #[arg(short = 'z', long)]
    pub elide_empty: bool,

    /// Split rules (e.g., '/PATTERN/', 'LINE_NUMBER', '{REPEAT}')
    #[arg(value_name = "RULE", required = true)]
    pub rules: Vec<String>,
}