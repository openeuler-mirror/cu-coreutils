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
fn test_install_basic() -> Result<(), Box<dyn std::error::Error>> { todo!() }

// 测试目录创建模式
#[test]
fn test_install_directory() -> Result<(), Box<dyn std::error::Error>> { todo!() }