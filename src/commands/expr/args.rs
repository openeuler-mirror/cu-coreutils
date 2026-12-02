// args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "expr",
    about = "Evaluate expressions",
    version = "1.0.0",
    allow_external_subcommands = true,
)]
pub struct ExprArgs {
    /// Expression to evaluate
    #[arg(num_args = 1..)]
    pub tokens: Vec<String>,
}