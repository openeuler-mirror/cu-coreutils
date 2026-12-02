use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "env",
    about = "View or temporarily modify environment variables and run a program in a modified environment",
    version = "1.0.0",
    allow_hyphen_values = true  // 允许命令参数包含破折号
)]
pub struct EnvArgs {
    /// Clear environment variables
    #[arg(short = 'i', long)]
    pub ignore_env: bool,

    /// Set environment variables (format: NAME=VALUE)
    #[arg(short = 'u', long = "unset", value_name = "NAME")]
    pub unset_vars: Vec<String>,

    /// Command and parameters to be executed
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub command: Vec<String>,
}