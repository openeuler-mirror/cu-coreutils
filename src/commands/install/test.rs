// src/commands/install/test.rs
use std::process::Command;
use tempfile::TempDir;
use std::fs::{self};

// 辅助函数：运行 install 命令并检查退出码
fn run_install_command(args: &[&str]) -> Result<std::process::ExitStatus, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("install")
        .args(args)
        .output()?;
    Ok(output.status)
}

// 测试基本文件安装
#[test]
fn test_install_basic() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = TempDir::new()?;
    let source_file = temp_dir.path().join("source.txt");
    let target_file = temp_dir.path().join("target.txt");
    
    // 创建源文件
    fs::write(&source_file, "test content")?;
    
    let status = run_install_command(&[
        source_file.to_str().unwrap(),
        target_file.to_str().unwrap()
    ])?;
    
    assert!(status.success());
    assert!(target_file.exists());
    assert_eq!(fs::read_to_string(target_file)?, "test content");
    
    Ok(())
}

// 测试目录创建模式
#[test]
fn test_install_directory() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = TempDir::new()?;
    let new_dir = temp_dir.path().join("new_directory");
    
    let status = run_install_command(&[
        "-d",
        new_dir.to_str().unwrap()
    ])?;
    
    assert!(status.success());
    assert!(new_dir.exists());
    assert!(new_dir.is_dir());
    
    Ok(())
}