// src/commands/head/test.rs
use std::process::Command;
use tempfile::NamedTempFile;
use std::io::Write;

// 辅助函数：运行 head 命令并捕获输出
fn run_head_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("head")
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    Ok(String::from_utf8(output.stdout)?)
}

// 创建测试文件
fn create_test_file(content: &str) -> Result<NamedTempFile, Box<dyn std::error::Error>> {
    let mut file = NamedTempFile::new()?;
    write!(file, "{}", content)?;
    Ok(file)
}

// 测试默认行数
#[test]
fn test_head_default_lines() -> Result<(), Box<dyn std::error::Error>> { todo!() }

// 测试自定义行数
#[test]
fn test_head_custom_lines() -> Result<(), Box<dyn std::error::Error>> { todo!() }

// 测试字节模式
#[test]
fn test_head_bytes() -> Result<(), Box<dyn std::error::Error>> { todo!() }


// 测试不存在的文件
#[test]
fn test_head_nonexistent_file() -> Result<(), Box<dyn std::error::Error>> { todo!() }