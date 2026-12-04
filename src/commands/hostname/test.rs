use std::process::Command;

// 运行 hostname 命令并捕获输出
fn run_hostname_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("hostname")
        .args(args)
        .output()?;
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

#[test]
fn test_hostname_default() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_hostname_command(&[])?;
    // 只检查非空即可
    assert!(!output.is_empty());
    Ok(())
}

#[test]
fn test_hostname_short() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_hostname_command(&["-s"])?;
    assert!(!output.is_empty());
    Ok(())
}