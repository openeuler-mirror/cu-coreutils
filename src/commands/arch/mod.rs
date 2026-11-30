mod args;
pub use args::ArchArgs;
use utilslib::command::Command;
use std::error::Error;

pub struct ArchCommand;

impl Command for ArchCommand {
    type Args = ArchArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        // Handle list flag
        if args.list {
            print_known_architectures();
            return Ok(());
        }

        // Handle build flag
        if args.build {
            print_build_architecture();
            return Ok(());
        }

        // Default behavior: print current machine architecture
        print_current_architecture();
        
        Ok(())
    }
}

/// Print the current machine architecture
fn print_current_architecture() {
    #[cfg(target_arch = "x86")]
    println!("i686");
    
    #[cfg(target_arch = "x86_64")]
    println!("x86_64");
    
    #[cfg(target_arch = "arm")]
    println!("arm");
    
    #[cfg(target_arch = "aarch64")]
    println!("aarch64");
    
    #[cfg(target_arch = "powerpc")]
    println!("powerpc");
    
    #[cfg(target_arch = "powerpc64")]
    println!("powerpc64");
    
    #[cfg(target_arch = "mips")]
    println!("mips");
    
    #[cfg(target_arch = "mips64")]
    println!("mips64");
    
    #[cfg(target_arch = "riscv64")]
    println!("riscv64");
    
    #[cfg(target_arch = "s390x")]
    println!("s390x");
    
    #[cfg(target_arch = "sparc64")]
    println!("sparc64");
    
    #[cfg(not(any(
        target_arch = "x86",
        target_arch = "x86_64",
        target_arch = "arm",
        target_arch = "aarch64",
        target_arch = "powerpc",
        target_arch = "powerpc64",
        target_arch = "mips",
        target_arch = "mips64",
        target_arch = "riscv64",
        target_arch = "s390x",
        target_arch = "sparc64"
    )))]
    println!("unknown");
}

/// Print the build architecture (architecture the tool was built for)
fn print_build_architecture() {
    // This is the same as current architecture in Rust since we compile for target
    print_current_architecture();
}

/// Print all known architectures
fn print_known_architectures() {
    let architectures = vec![
        "alpha", "arc", "arm", "arm64", "armv4l", "armv5tel", "armv6l", "armv7l", "armv8l",
        "cris", "i386", "i486", "i586", "i686", "ia64", "loongarch64", "m68k", "mips", "mips64",
        "mips64el", "mipsel", "nios2", "powerpc", "powerpc64", "powerpc64le", "riscv32", "riscv64",
        "s390", "s390x", "sh", "sh64", "sparc", "sparc64", "x86_64",
    ];

    for arch in architectures {
        println!("{}", arch);
    }
}


#[cfg(test)]
mod test;