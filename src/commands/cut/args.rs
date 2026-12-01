// src/commands/cut/args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "cut",
    about = "Remove sections from each line of files",
    version = "1.0.0",
    override_usage = "cut OPTION... [FILE]..."
)]
pub struct CutArgs {
    /// Input files (use '-' for stdin)
    #[arg(default_value = "-", value_name = "FILE")]
    pub files: Vec<String>,

    /// Select only these bytes
    #[arg(short = 'b', long = "bytes", value_name = "LIST")]
    pub bytes: Option<String>,

    /// Select only these characters
    #[arg(short = 'c', long = "chars", value_name = "LIST")]
    pub chars: Option<String>,

    /// Select only these fields
    #[arg(short = 'f', long = "fields", value_name = "LIST")]
    pub fields: Option<String>,

    /// Use DELIM instead of TAB for field delimiter
    #[arg(short = 'd', long = "delimiter", value_name = "DELIM", default_value = "\t")]
    pub delimiter: String,

    /// Output only lines containing delimiter
    #[arg(short = 's', long = "only-delimited")]
    pub only_delimited: bool,

    /// Complement the set of selected bytes, characters or fields
    #[arg(long = "complement")]
    pub complement: bool,

    /// Use line terminating character as NUL (\0) instead of \n
    #[arg(short = 'z', long = "zero-terminated")]
    pub zero_terminated: bool,
}