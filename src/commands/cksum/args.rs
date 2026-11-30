use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "cksum",
    about = "Print CRC checksum and byte counts for files",
    version = "1.0.0",
)]
pub struct CksumArgs {
    /// Files to process (use '-' for stdin)
    #[arg(value_name = "FILE", default_value = "-")]
    pub files: Vec<String>,
}