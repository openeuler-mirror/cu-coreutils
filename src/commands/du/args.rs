use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "du",
    about = "Estimate file space usage",
    version = "1.0.0",
    max_term_width = 100
)]
pub struct DuArgs {
    /// Display sizes in human-readable format (e.g., 1K 234M 2G)
    #[arg(short = 'H', long)]
    pub human: bool,

    /// Summarize total usage (for directories)
    #[arg(short = 's', long = "summarize")]
    pub summarize: bool,

    /// Count sizes many times if hard linked
    #[arg(short = 'l', long = "count-links")]
    pub count_links: bool,

    /// Files/directories to analyze (default: current dir)
    #[arg(value_name = "FILE", default_value = ".")]
    pub paths: Vec<String>,
}