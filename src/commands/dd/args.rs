// args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "dd",
    about = "Copy and convert files",
    version = "1.0.0",
)]
pub struct DdArgs {
    /// Set input and output block size (overrides ibs and obs)
    #[arg(long, value_name = "BYTES")]
    pub bs: Option<String>,

    /// Copy only N input blocks
    #[arg(long, value_name = "N")]
    pub count: Option<String>,

    /// Set input block size (default: 512)
    #[arg(long, value_name = "BYTES")]
    pub ibs: Option<String>,

    /// Read from FILE instead of stdin
    #[arg(long, value_name = "FILE")]
    pub if_: Option<String>,

    /// Set output block size (default: 512)
    #[arg(long, value_name = "BYTES")]
    pub obs: Option<String>,

    /// Write to FILE instead of stdout
    #[arg(long, value_name = "FILE")]
    pub of: Option<String>,

    /// Skip N obs-sized blocks at start of output
    #[arg(long, value_name = "N")]
    pub seek: Option<String>,

    /// Skip N ibs-sized blocks at start of input
    #[arg(long, value_name = "N")]
    pub skip: Option<String>,

    /// Additional operands in key=value format
    #[arg(num_args = 0..)]
    pub operands: Vec<String>,
}