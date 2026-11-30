// args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "base64",
    about = "Base64 encode or decode data",
    version = "1.0.0",
)]
pub struct Base64Args {
    /// Decode the input data
    #[arg(short = 'd', long = "decode")]
    pub decode: bool,

    /// When decoding, ignore non-alphabet characters
    #[arg(short = 'i', long = "ignore-garbage")]
    pub ignore_garbage: bool,

    /// Input file (defaults to stdin if not specified)
    #[arg(value_name = "FILE")]
    pub file: Option<String>,
}