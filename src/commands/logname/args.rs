use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "logname",
    about = "Print current login name",
    version = "1.0.0",
    override_usage = "logname [OPTION]",
    after_help = "GNU coreutils compatible implementation"
)]
pub struct LognameArgs { }