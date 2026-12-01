use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "date",
    about = "Display or set the system date and time",
    version = "1.0.0",
)]
pub struct DateArgs {
    /// Display the date in RFC 2822 format
    #[arg(short = 'R', long)]
    pub rfc2822: bool,

    /// Display the date in ISO 8601 format
    #[arg(short = 'I', long)]
    pub iso8601: bool,

    /// Set the system date and time (requires root)
    #[arg(short = 's', long, value_name = "STRING")]
    pub set: Option<String>,

    /// Display the date using the specified format
    #[arg(short = 'f', long, value_name = "FORMAT")]
    pub format: Option<String>,
}