use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "basename",
    about = "Strip directory and suffix from filenames",
    version = "1.0.0",
)]
pub struct BasenameArgs {
    /// Input path
    #[arg(required = true, value_name = "NAME")]
    pub name: String,

    /// Suffix to remove from the name
    #[arg(value_name = "SUFFIX")]
    pub suffix: Option<String>,

    /// Support multiple arguments and treat each as a NAME
    #[arg(short = 'a', long)]
    pub multiple: bool,
}