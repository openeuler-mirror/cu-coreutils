use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "cat",
    about = "Concatenate and print files",
    version = "1.0.0",
)]
pub struct CatArgs {
    /// Number all output lines
    #[arg(short = 'n', long)]
    pub number: bool,

    /// Number non-empty output lines
    #[arg(short = 'b', long)]
    pub number_nonblank: bool,

    /// Show non-printing characters (with ^ and M- notation)
    #[arg(short = 'v', long)]
    pub show_nonprinting: bool,

    /// Show ends with $
    #[arg(short = 'E', long)]
    pub show_ends: bool,

    /// Show tabs as ^I
    #[arg(short = 'T', long)]
    pub show_tabs: bool,

    /// Squeeze multiple adjacent blank lines
    #[arg(short = 's', long)]
    pub squeeze_blank: bool,

    /// Input files (use '-' for stdin)
    #[arg(name = "FILE", default_value = "-")]
    pub files: Vec<String>,
}