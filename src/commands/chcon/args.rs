// // args.rs
// use clap::Parser;

// #[derive(Parser, Debug)]
// #[command(
//     name = "chcon",
//     about = "Change file security context",
//     version = "1.0.0",
// )]
// pub struct ChconArgs {
//     /// Security context to apply
//     #[arg(value_name = "CONTEXT")]
//     pub context: Option<String>,

//     /// Files to modify
//     #[arg(required = true, value_name = "FILE")]
//     pub files: Vec<String>,

//     /// Recursively change files and directories
//     #[arg(short = 'R', long)]
//     pub recursive: bool,

//     /// Reference file whose context should be used instead of specifying a context
//     #[arg(short = 'r', long, value_name = "FILE")]
//     pub reference: Option<String>,

//     /// Verbose output
//     #[arg(short = 'v', long)]
//     pub verbose: bool,
// }