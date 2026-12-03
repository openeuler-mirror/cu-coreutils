// src/commands/fmt/test.rs
use std::process::Command;
use tempfile::NamedTempFile;
use std::io::Write;

// 辅助函数：运行 fmt 命令并捕获输出
fn run_fmt_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("fmt")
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

// 测试基本文本格式化
#[test]
fn test_fmt_basic() -> Result<(), Box<dyn std::error::Error>> { todo!() }

// 测试自定义宽度
#[test]
fn test_fmt_custom_width() -> Result<(), Box<dyn std::error::Error>> { todo!() }

// 测试多段落处理
#[test]
fn test_fmt_multiple_paragraphs() -> Result<(), Box<dyn std::error::Error>> { todo!() }

// 测试不存在的文件
#[test]
fn test_fmt_nonexistent_file() -> Result<(), Box<dyn std::error::Error>> { todo!() }