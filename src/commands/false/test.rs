// src/commands/false/test.rs
use std::process::Command;

// 辅助函数：运行 false 命令并检查退出码
fn run_false_command() -> Result<std::process::ExitStatus, Box<dyn std::error::Error>> {
    // 运行命令并返回退出状态
    let output = Command::new("target/debug/cu-coreutils")
        .arg("false")
        .output()?;
    
    Ok(output.status)
}

// 测试false命令总是返回非零退出码
#[test]
fn test_false_returns_non_zero() -> Result<(), Box<dyn std::error::Error>> {
    let status = run_false_command()?;
    
    // false命令应该总是返回非零退出码
    assert!(!status.success());
    assert_ne!(status.code(), Some(0));
    
    Ok(())
}

// 测试false命令没有输出
#[test]
fn test_false_no_output() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("false")
        .output()?;
    
    // false命令不应该有任何标准输出
    assert!(output.stdout.is_empty());
    
    Ok(())
}

// 测试false命令的退出码具体值
#[test]
fn test_false_exit_code() -> Result<(), Box<dyn std::error::Error>> {
    let status = run_false_command()?;
    
    // 通常false命令返回1，但具体实现可能不同
    // 只要是非零就是正确的
    assert!(status.code().is_some_and(|code| code != 0));
    
    Ok(())
}