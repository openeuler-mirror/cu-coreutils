use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "ln",
    about = "Make links between files",
    version = "1.0.0",
    override_usage = "\
ln [OPTION]... [-T] TARGET LINK_NAME
ln [OPTION]... TARGET... DIRECTORY
ln [OPTION]... -t DIRECTORY TARGET...",
    help_template = "\
Make links between files.

Usage:
  {usage}

Options:
{options}

Examples:
  ln -s /bin/bash bash          # Create symbolic link
  ln file1 file2 /backup/       # Create hard links in directory
  ln -sf existing new           # Force create symbolic link"
)]
pub struct LnArgs {
    /// Create symbolic links instead of hard links
    #[arg(short = 's', long = "symbolic")]
    pub symbolic: bool,

    /// Remove existing destination files
    #[arg(short = 'f', long = "force")]
    pub force: bool,

    /// Prompt before overwrite
    #[arg(short = 'i', long = "interactive")]
    pub interactive: bool,

    /// Treat LINK_NAME as a normal file if it is a symbolic link to a directory
    #[arg(short = 'T', long = "no-target-directory")]
    pub no_target_directory: bool,

    /// Specify the target directory
    #[arg(short = 't', long = "target-directory", value_name = "DIRECTORY")]
    pub target_directory: Option<String>,

    /// Avoid following symbolic links when processing targets
    #[arg(short = 'P', long = "physical")]
    pub physical: bool,

    /// Report what is being done
    #[arg(short = 'v', long = "verbose")]
    pub verbose: bool,

    /// Backup each existing destination file
    #[arg(long = "backup", value_name = "CONTROL")]
    pub backup: Option<String>,

    /// Like --backup but does not accept an argument
    #[arg(short = 'b')]
    pub b: bool,

    /// Source files to link
    #[arg(required = true, value_name = "TARGET", num_args = 1..)]
    pub targets: Vec<String>,

    /// Link name or target directory
    #[arg(required = true, value_name = "LINK_NAME_OR_DIRECTORY")]
    pub link_name_or_directory: Option<String>,
}