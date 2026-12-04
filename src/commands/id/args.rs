use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, ValueEnum)]
pub enum IdOutputFormat {
    /// Display only the user ID
    User,
    /// Display only the group ID
    Group,
    /// Display only the effective user ID
    EffectiveUser,
    /// Display only the effective group ID
    EffectiveGroup,
    /// Display all information in human-readable format
    Human,
    /// Display all information as name
    Name,
}

#[derive(Parser, Debug)]
#[command(
    name = "id",
    about = "Print user and group information",
    version = "1.0.0",
    override_usage = "id [OPTIONS] [USERNAME]",
    help_template = "\
Print user and group information.

Usage: {usage}

Options:
{options}"
)]
pub struct IdArgs {
    /// Display only the effective user ID
    #[arg(short = 'u', long)]
    pub user: bool,

    /// Display only the effective group ID
    #[arg(short = 'g', long)]
    pub group: bool,

    /// Display only the effective IDs
    #[arg(short = 'G', long)]
    pub groups: bool,

    /// Display name instead of number
    #[arg(short = 'n', long)]
    pub name: bool,

    /// Display real ID instead of effective ID
    #[arg(short = 'r', long)]
    pub real: bool,

    /// Display in human-readable format
    #[arg(short = 'H', long)]
    pub human: bool,

    /// Specify output format
    #[arg(short = 'f', long, value_enum)]
    pub format: Option<IdOutputFormat>,

    /// User to query (defaults to current user)
    pub username: Option<String>,
}