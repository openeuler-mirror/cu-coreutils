use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "head",
    about = "Print the first parts of files",
    version = "1.0.0",
    override_usage = "head [OPTION]... [FILE]..."
)]
pub struct HeadArgs {
    #[arg(short = 'n', long, default_value_t = 10, value_name = "NUM")]
    pub lines: usize,

    #[arg(short = 'c', long, value_name = "NUM", conflicts_with = "lines")]
    pub bytes: Option<usize>,

    #[arg(short = 'q', long, help = "Never print headers")]
    pub quiet: bool,

    #[arg(short = 'v', long, help = "Always print headers")]
    pub verbose: bool,

    #[arg(name = "FILE", default_value = "-")]
    pub files: Vec<String>,
    
}