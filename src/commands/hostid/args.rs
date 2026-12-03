use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "hostid",
    about = "Print numeric host identifier",
    version = "1.0.0",
    override_usage = "hostid [OPTION]",
    help_template = "\
Print numeric host identifier.

Usage: {usage}

Options:
{options}"
)]
pub struct HostidArgs {
    
}