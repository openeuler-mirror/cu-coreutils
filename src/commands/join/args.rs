use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "join",
    about = "Join lines of two files on a common field",
    version = "1.0.0",
)]
pub struct JoinArgs {
    /// First file to join (use - for stdin)
    #[arg(value_name = "FILE1")]
    pub file1: String,

    /// Second file to join (use - for stdin)
    #[arg(value_name = "FILE2")]
    pub file2: String,

    /// Field to join on (default: 1)
    #[arg(short = '1', long = "field1", value_name = "FIELD", default_value = "1")]
    pub field1: usize,

    /// Field to join on for second file (default: 1)
    #[arg(short = '2', long = "field2", value_name = "FIELD", default_value = "1")]
    pub field2: usize,

    /// Use character as field separator (default: whitespace)
    #[arg(short = 't', long = "separator", value_name = "CHAR")]
    pub separator: Option<char>,

    /// Use empty string for missing fields
    #[arg(short = 'e', long = "empty")]
    pub empty: bool,

    /// Case insensitive comparison
    #[arg(short = 'i', long = "ignore-case")]
    pub ignore_case: bool,

    /// Output format string
    #[arg(short = 'o', long = "output", value_name = "FORMAT")]
    pub output_format: Option<String>,

    /// Output unmatched lines from file1
    #[arg(short = 'a', long = "unmatched1")]
    pub unmatched1: bool,

    /// Output unmatched lines from file2
    #[arg(short = 'b', long = "unmatched2")]
    pub unmatched2: bool,

    /// Verbose output
    #[arg(short = 'v', long = "verbose")]
    pub verbose: bool,
}