use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, ValueEnum)]
pub enum HostnameOperation {
    /// Show the system's host name
    Show,
    /// Show the network node hostname
    Node,
    /// Show the DNS domain name
    Domain,
    /// Show the FQDN (Fully Qualified Domain Name)
    Fqdn,
    /// Show all information in short format
    Short,
    /// Show all information in long format
    Long,
    /// Set the system's host name (requires root)
    Set,
}

#[derive(Parser, Debug)]
#[command(
    name = "hostname",
    about = "Show or set the system's host name",
    version = "1.0.0",
    override_usage = "hostname [OPTIONS] [HOSTNAME]",
    help_template = "\
Show or set the system's host name.

Usage: {usage}

Options:
{options}"
)]
pub struct HostnameArgs {
    /// Display the alias name of the host
    #[arg(short = 'a', long)]
    pub alias: bool,

    /// Display the IP address(es) of the host
    #[arg(short = 'i', long)]
    pub ip_address: bool,

    /// Display the DNS domain name
    #[arg(short = 'd', long)]
    pub domain: bool,

    /// Display the FQDN (Fully Qualified Domain Name)
    #[arg(short = 'f', long)]
    pub fqdn: bool,

    /// Display the short host name (the part before the first dot)
    #[arg(short = 's', long)]
    pub short: bool,

    /// Display all information in long format
    #[arg(short = 'A', long)]
    pub all: bool,

    /// Display all information in short format
    #[arg(short = 'y', long)]
    pub yp: bool,

    /// Set the host name (requires root)
    #[arg(short)]
    pub name: Option<String>,
}