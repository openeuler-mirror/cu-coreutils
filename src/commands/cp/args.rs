use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "cp",
    about = "Copy files and directories",
    version = "1.0.0",
)]
pub struct CpArgs {
    /// Copy directories recursively
    #[arg(short = 'r', long = "recursive")]
    pub recursive: bool,

    /// Force overwrite if destination exists
    #[arg(short = 'f', long = "force")]
    pub force: bool,

    /// Prompt before overwrite
    #[arg(short = 'i', long = "interactive")]
    pub interactive: bool,

    /// Preserve file attributes (mode, ownership, timestamps)
    #[arg(short = 'p', long = "preserve")]
    pub preserve: bool,

    /// Source files/directories
    #[arg(required = true, value_name = "SOURCE")]
    pub sources: Vec<String>,

    /// Destination path
    #[arg(required = true, value_name = "DEST")]
    pub destination: String,
}