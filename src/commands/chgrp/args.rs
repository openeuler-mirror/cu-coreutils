// src/lib/fs/args/chgrp.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "chgrp",
    about = "Change group ownership of files/directories",
    version = "1.0.0",
)]
pub struct ChgrpArgs {
    /// Group name or numeric ID
    #[arg(value_name = "GROUP")]
    pub group: String,

    /// Change files and directories recursively
    #[arg(short = 'R', long)]
    pub recursive: bool,

    /// Suppress most error messages
    #[arg(short = 'f', long = "silent", long = "quiet")]
    pub silent: bool,

    /// Files or directories to change
    #[arg(required = true, value_name = "FILE")]
    pub files: Vec<String>,
}