// src/commands/groups/args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "groups",
    about = "Print group memberships for a user",
    version = "1.0.0"
)]
pub struct GroupsArgs {
    /// Specify username(s) to query
    pub usernames: Vec<String>,
}