// src/commands/hostname/mod.rs
mod args;
pub use args::HostnameArgs;
use utilslib::command::Command;
use utilslib::sys::sysinfo;
use std::error::Error;
use std::process;

/// GNU compatible hostname command implementation
pub struct HostnameCommand;

impl Command for HostnameCommand {
    type Args = HostnameArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        if let Some(name) = args.name {
            // 设置主机名模式
            set_hostname(&name)
        } else {
            // 显示模式
            show_hostname_info(args)
        }
    }
}

/// 显示主机名信息
fn show_hostname_info(args: HostnameArgs) -> Result<(), Box<dyn Error>> {
    // 检查互斥选项
    let active_options = [
        args.alias,
        args.ip_address,
        args.domain,
        args.fqdn,
        args.short,
        args.all,
        args.yp,
    ].iter().filter(|&&x| x).count();

    if active_options > 1 {
        eprintln!("hostname: cannot specify more than one option");
        process::exit(1);
    }

    // 处理各选项
    match true {
        _ if args.alias => show_alias(),
        _ if args.ip_address => show_ip_address(),
        _ if args.domain => show_domain(),
        _ if args.fqdn => show_fqdn(),
        _ if args.short => show_short(),
        _ if args.all => show_all(),
        _ if args.yp => show_yp(),
        _ => show_default(),
    }
}

/// 默认显示完整主机名
fn show_default() -> Result<(), Box<dyn Error>> {
    println!("{}", sysinfo::full_hostname()?);
    Ok(())
}

/// 显示FQDN
fn show_fqdn() -> Result<(), Box<dyn Error>> {
    println!("{}", sysinfo::full_hostname()?);
    Ok(())
}

/// 显示短主机名
fn show_short() -> Result<(), Box<dyn Error>> {
    println!("{}", sysinfo::short_hostname()?);
    Ok(())
}

/// 显示域名部分
fn show_domain() -> Result<(), Box<dyn Error>> {
    if let Some(domain) = sysinfo::domain_name()? {
        println!("{}", domain);
    }
    Ok(())
}

/// 显示IP地址
fn show_ip_address() -> Result<(), Box<dyn Error>> {
    let ips = sysinfo::ip_addresses()?;
    if ips.is_empty() {
        println!("no IP address found");
    } else {
        println!("{}", ips.iter()
            .map(|ip| ip.to_string())
            .collect::<Vec<_>>()
            .join(" "));
    }
    Ok(())
}

/// 显示别名 (简化实现)
fn show_alias() -> Result<(), Box<dyn Error>> {
    println!("{}", sysinfo::full_hostname()?);
    Ok(())
}

/// 显示所有信息
fn show_all() -> Result<(), Box<dyn Error>> {
    let hostname = sysinfo::full_hostname()?;
    let short = sysinfo::short_hostname()?;
    let domain = sysinfo::domain_name()?;
    let ips = sysinfo::ip_addresses()?;

    println!("Hostname:");
    println!("  FQDN: {}", hostname);
    println!("  Short: {}", short);
    if let Some(domain) = domain {
        println!("  Domain: {}", domain);
    }
    
    println!("\nNetwork:");
    if ips.is_empty() {
        println!("  No IP addresses found");
    } else {
        println!("  IP addresses: {}", ips.iter()
            .map(|ip| ip.to_string())
            .collect::<Vec<_>>()
            .join(", "));
    }
    
    Ok(())
}

/// 显示YP/NIS域名 (简化实现)
fn show_yp() -> Result<(), Box<dyn Error>> {
    println!("{}", sysinfo::short_hostname()?);
    Ok(())
}

/// 设置主机名
fn set_hostname(name: &str) -> Result<(), Box<dyn Error>> {
    #[cfg(target_os = "linux")]
    {
        use std::fs;
        
        // 验证主机名格式
        if name.is_empty() || name.len() > 64 {
            return Err("hostname: name too long".into());
        }
        
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.') {
            return Err("hostname: invalid characters".into());
        }
        
        // 设置临时主机名
        fs::write("/proc/sys/kernel/hostname", name)?;
        
        // 持久化到/etc/hostname
        if fs::metadata("/etc/hostname").is_ok() {
            fs::write("/etc/hostname", name)?;
        }
        
        sysinfo::clear_cache();
        Ok(())
    }
    
    #[cfg(not(target_os = "linux"))]
    {
        Err("setting hostname is only supported on Linux".into())
    }
}

#[cfg(test)]
mod test;