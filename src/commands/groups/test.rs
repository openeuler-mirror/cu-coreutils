// src/commands/groups/test.rs
use std::process::Command;

// 辅助函数：运行 groups 命令并捕获输出
fn run_groups_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("groups")
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    Ok(String::from_utf8(output.stdout)?)
}

// 测试当前用户的组信息
#[test]
fn test_groups_current_user() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_groups_command(&[])?;
    
    // 输出应该包含一些组名（至少有一个）
    assert!(!output.trim().is_empty());
    assert!(output.contains(' ')); // 可能包含多个组
    
    Ok(())
}

// 测试指定用户（当前用户自己）
#[test]
fn test_groups_specific_user() -> Result<(), Box<dyn std::error::Error>> {
    // 获取当前用户名
    let whoami_output = Command::new("whoami").output()?;
    let username = String::from_utf8(whoami_output.stdout)?.trim().to_string();
    
    let output = run_groups_command(&[&username])?;
    
    // 应该输出至少一个组
    assert!(!output.trim().is_empty());
    
    Ok(())
}

// 测试不存在的用户
#[test]
fn test_groups_nonexistent_user() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("groups")
        .arg("nonexistent_user_12345")
        .output()?;
    
    // 应该返回错误
    assert!(!output.status.success());
    
    Ok(())
}