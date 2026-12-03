use std::process::Command;

// 辅助函数：运行 hostid 命令并捕获输出
fn run_hostid_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("hostid")
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

// 测试基本输出格式（8位十六进制）
#[test]
fn test_hostid_format() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_hostid_command(&[])?;
    assert_eq!(output.len(), 8);
    assert!(u32::from_str_radix(&output, 16).is_ok(), "输出不是有效的十六进制数");
    Ok(())
}

// 测试多余参数（应忽略或报错，视实现而定）
#[test]
fn test_hostid_extra_args() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("hostid")
        .arg("--unknown")
        .output()?;
    // clap 默认会报错
    assert!(!output.status.success());
    Ok(())
}