// src/commands/ln/test.rs
use std::process::Command;
use tempfile::TempDir;
use std::fs::{self};

// 辅助函数：运行 ln 命令并检查退出码
fn run_ln_command(args: &[&str]) -> Result<std::process::ExitStatus, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("ln")
    // let output = Command::new("ln")
        .args(args)
        .output()?;
    Ok(output.status)
}

// 测试创建硬链接
#[test]
fn test_ln_hard_link() -> Result<(), Box<dyn std::error::Error>> { todo!() }

// 测试创建符号链接
#[test]
fn test_ln_symbolic_link() -> Result<(), Box<dyn std::error::Error>> { todo!() }

// 测试批量创建链接到目录
#[test]
fn test_ln_multiple_to_directory() -> Result<(), Box<dyn std::error::Error>> { todo!() }