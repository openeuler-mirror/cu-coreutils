// src/lib/io/args/comm.rs
use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "comm",
    about = "Compare two sorted files line by line",
    version = "1.0.0",
    after_help = r#"
EXAMPLES:
  comm file1 file2               # Basic comparison
  comm -12 file1 file2           # Show only lines common to both files
  comm -3 file1 file2 | sed 's/^\t//' # Show lines unique to each file (like diff)
"#
)]
pub struct CommArgs {
    /// Suppress lines unique to FILE1
    #[arg(short = '1')]
    pub suppress_col1: bool,

    /// Suppress lines unique to FILE2
    #[arg(short = '2')]
    pub suppress_col2: bool,

    /// Suppress lines common to both files
    #[arg(short = '3')]
    pub suppress_col3: bool,

    /// Check that input is correctly sorted
    #[arg(short = 'c', long)]
    pub check: bool,

    /// First input file (use '-' for stdin)
    #[arg(value_name = "FILE1")]
    pub file1: String,

    /// Second input file (use '-' for stdin)
    #[arg(value_name = "FILE2")]
    pub file2: String,
}