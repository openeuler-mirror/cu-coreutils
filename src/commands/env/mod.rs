mod args;
pub use args::EnvArgs;
use utilslib::command::Command;
use utilslib::env;
use std::error::Error;

pub struct EnvCommand;

impl Command for EnvCommand {
    type Args = EnvArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        let base_env = env::current_env();
        let new_env = env::prepare_env(
            &base_env,
            args.ignore_env,
            &args.unset_vars,
        );

        // 执行命令或打印环境
        env::exec_with_env(&args.command, &new_env)?;
        Ok(())
    }
}

#[cfg(test)]
mod test;