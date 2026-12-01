use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "dirname",
    about = "Strip last component from file name",
    version = "1.0.0",
    override_usage = "dirname [OPTION] NAME...",
    help_template = "\
Strip last component from file name.

Usage: {usage}

Options:
{options}"
)]
pub struct DirnameArgs {
    /// Suppress newline at end of output
    #[arg(short = 'z', long)]
    pub zero: bool,

    /// Input paths
    #[arg(required = true)]
    pub names: Vec<String>,
}