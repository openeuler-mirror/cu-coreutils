// src/lib/fs/args/chroot.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "chroot",
    about = "Run command with special root directory",
    version = "1.0.0",
    // GNU 风格帮助信息
    after_help = r#"
EXAMPLES:
  chroot /mnt/newroot /bin/sh      # Launch shell in new root
  chroot /mnt/newroot              # Default to $SHELL or /bin/sh
"#
)]
pub struct ChrootArgs {
    /// Directory to use as new root
    #[arg(value_name = "NEWROOT", required = true)]
    pub newroot: String,

    /// Command to run (default: $SHELL or /bin/sh)
    #[arg(value_name = "COMMAND")]
    pub command: Option<String>,

    /// Arguments for the command
    #[arg(value_name = "ARG", last = true)]
    pub args: Vec<String>,
}