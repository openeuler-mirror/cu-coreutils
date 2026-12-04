// src/commands/link/test.rs
use std::process::Command;
use tempfile::TempDir;
use std::fs::{self};

// 辅助函数：运行 link 命令并检查退出码
fn run_link_command(args: &[&str]) -> Result<std::process::ExitStatus, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("link")
        .args(args)
        .output()?;
    Ok(output.status)
}

// 测试创建硬链接
#[test]
fn test_link_basic() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = TempDir::new()?;
    let source_file = temp_dir.path().join("source.txt");
    let link_file = temp_dir.path().join("link.txt");
    
    // 创建源文件
    fs::write(&source_file, "test content")?;
    
    let status = run_link_command(&[
        source_file.to_str().unwrap(),
        link_file.to_str().unwrap()
    ])?;
    
    assert!(status.success());
    assert!(link_file.exists());
    assert_eq!(fs::read_to_string(link_file)?, "test content");
    
    Ok(())
}

// 测试目标文件不存在的情况
#[test]
fn test_link_nonexistent_target() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = TempDir::new()?;
    let nonexistent_file = temp_dir.path().join("nonexistent.txt");
    let link_file = temp_dir.path().join("link.txt");
    
    let status = run_link_command(&[
        nonexistent_file.to_str().unwrap(),
        link_file.to_str().unwrap()
    ])?;
    
    assert!(!status.success());
    assert!(!link_file.exists());
    
    Ok(())
}

// 测试父目录不存在的情况
#[test]
fn test_link_parent_not_exists() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = TempDir::new()?;
    let source_file = temp_dir.path().join("source.txt");
    let link_file = temp_dir.path().join("nonexistent_dir/link.txt");
    
    fs::write(&source_file, "test content")?;
    
    let status = run_link_command(&[
        source_file.to_str().unwrap(),
        link_file.to_str().unwrap()
    ])?;
    
    assert!(!status.success());
    assert!(!link_file.exists());
    
    Ok(())
}