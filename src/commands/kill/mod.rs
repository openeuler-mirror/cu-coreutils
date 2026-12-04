mod args;
pub use args::{KillArgs, Signal};
use utilslib::command::Command;
use std::error::Error;

pub struct KillCommand;

impl Command for KillCommand {
    type Args = KillArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        use utilslib::sys::process::send_signal;
        
        let sig = args.signal.unwrap_or(Signal::TERM) as i32;
        let mut failed = false;
        
        for pid in args.pids {
            match send_signal(pid, sig) {
                Ok(_) => println!("Sent signal {} to PID {}", sig, pid),
                Err(e) => {
                    eprintln!("Failed to signal PID {}: {:?}", pid, e);
                    failed = true;
                }
            }
        }
        
        if failed {
            Err("One or more processes could not be signaled".into())
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod test;