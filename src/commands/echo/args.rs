use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "echo",
    about = "Display a line of text",
    version = "1.0.0",
    allow_hyphen_values = true  // 允许参数值以连字符开头
)]
pub struct EchoArgs {
    /// Do not output the trailing newline
    #[arg(short = 'n')]
    pub no_newline: bool,

    /// Enable interpretation of backslash escapes
    #[arg(short = 'e')]
    pub escapes: bool,

    /// Disable interpretation of backslash escapes (default)
    #[arg(short = 'E')]
    pub no_escapes: bool,

    /// The text to be displayed
    #[arg(required = true, trailing_var_arg = true)]
    pub text: Vec<String>,
}