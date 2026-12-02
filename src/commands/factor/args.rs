// src/commands/factor/args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "factor",
    about = "Print prime factors of specified integers",
    version = "1.0.0",
    override_usage = "factor [OPTION] [NUMBER]...",
    help_template = "\
Print the prime factors of each specified NUMBER. If none are specified, read them from standard input.

Usage: {usage}

Options:
{options}"
)]
pub struct FactorArgs {
    /// Numbers to factorize
    #[arg(value_name = "NUMBER")]
    pub numbers: Vec<String>,
}