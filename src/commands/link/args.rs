use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "link",
    about = "Create file hard links (single target only)",
    version = "1.0.0",
    override_usage = "\
link [OPTION]... TARGET LINK_NAME",
    help_template = "\
Create file hard links (single target only).

Usage: {usage}

Options:
{options}"
)]
pub struct LinkArgs {
    #[arg(required = true, value_name = "TARGET")]
    pub target: String,  

    #[arg(required = true, value_name = "LINK_NAME")]
    pub link_name: String,  // 明确区分目标名和链接名
}