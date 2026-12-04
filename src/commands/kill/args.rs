use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, ValueEnum)]
#[allow(non_camel_case_types)]
#[allow(clippy::upper_case_acronyms)]
pub enum Signal {
    HUP = 1,
    INT = 2,
    QUIT = 3,
    KILL = 9,
    TERM = 15,
}

#[derive(Parser, Debug)]
#[command(
    name = "kill",
    about = "Send signals to processes",
    version = "1.0.0",
    override_usage = "kill [-s SIGNAL | -SIGNAL] PID...",
    help_template = "\
Send signals to processes.

Usage: {usage}

Options:
{options}"
)]
pub struct KillArgs {
    /// Specify the signal to send
    #[arg(short = 's', long, value_enum)]
    pub signal: Option<Signal>,

    /// Process IDs to signal
    #[arg(required = true, value_name = "PID")]
    pub pids: Vec<i32>,
}