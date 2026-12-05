// src/commands/logname/test.rs
use std::process::Command;

// 辅助函数：运行 logname 命令并捕获输出
fn run_logname_command() -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("logname")
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    Ok(String::from_utf8(output.stdout)?)
}

// 测试logname输出有效用户名
#[test]
fn test_logname_output() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_logname_command()?;
    let username = output.trim();
    
    // 用户名应该非空且不包含非法字符
    assert!(!username.is_empty());
    assert!(!username.contains('\n'));
    assert!(!username.contains('\r'));
    assert!(!username.contains(' '));
    
    Ok(())
}

// 测试logname退出码
#[test]
fn test_logname_exit_code() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("logname")
        .output()?;
    
    assert!(output.status.success());
    
    Ok(())
}

// 测试logname输出格式
#[test]
fn test_logname_output_format() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_logname_command()?;
    
    // 输出应该只有一行，包含用户名
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 1);
    assert!(!lines[0].is_empty());
    
    Ok(())
}