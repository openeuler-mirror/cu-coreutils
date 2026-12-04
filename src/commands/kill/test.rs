// src/commands/kill/test.rs
use std::process::Command;

// 辅助函数：运行 kill 命令并检查退出码
fn run_kill_command(args: &[&str]) -> Result<std::process::ExitStatus, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("kill")
        .args(args)
        .output()?;
    Ok(output.status)
}

// 测试向不存在的进程发送信号（应该失败）
#[test]
fn test_kill_nonexistent_process() -> Result<(), Box<dyn std::error::Error>> {
    let status = run_kill_command(&["999999"])?;
    
    // 向不存在的进程发送信号应该失败
    assert!(!status.success());
    
    Ok(())
}

// 测试指定信号
#[test]
fn test_kill_with_signal() -> Result<(), Box<dyn std::error::Error>> {
    let status = run_kill_command(&["-s", "TERM", "999999"])?;
    
    // 应该失败（进程不存在），但测试命令语法正确
    assert!(!status.success());
    
    Ok(())
}