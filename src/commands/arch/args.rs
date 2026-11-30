use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "arch",
    about = "Print machine architecture",
    version = "1.0.0",
    override_usage = "arch [OPTION]...",
)]
pub struct ArchArgs {
    /// Print the architecture for which the compiler built the tool
    #[arg(short = 'b', long)]
    pub build: bool,

    /// Print all known architectures
    #[arg(short = 'l', long)]
    pub list: bool,
}