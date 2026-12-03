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
fn test_fmt_basic() -> Result<(), Box<dyn std::error::Error>> {
    let content = "This is a long text that should be wrapped to fit within the specified width when formatted properly.";
    let file = create_test_file(content)?;
    let path = file.path().to_string_lossy();
    
    let output = run_fmt_command(&[&*path])?;
    
    // 检查输出是否被正确换行
    for line in output.lines() {
        if !line.is_empty() {
            assert!(line.len() <= 75); // 默认宽度
        }
    }
    
    Ok(())
}

// 测试自定义宽度
#[test]
fn test_fmt_custom_width() -> Result<(), Box<dyn std::error::Error>> {
    let content = "Short text that will be formatted to a very small width for testing purposes.";
    let file = create_test_file(content)?;
    let path = file.path().to_string_lossy();
    
    let output = run_fmt_command(&["-w", "20", &*path])?;
    
    // 检查是否遵守自定义宽度
    for line in output.lines() {
        if !line.is_empty() {
            assert!(line.len() <= 20);
        }
    }
    
    Ok(())
}

// 测试多段落处理
#[test]
fn test_fmt_multiple_paragraphs() -> Result<(), Box<dyn std::error::Error>> {
    let content = "First paragraph with some text.\n\nSecond paragraph with different text.";
    let file = create_test_file(content)?;
    let path = file.path().to_string_lossy();
    
    let output = run_fmt_command(&[&*path])?;
    
    // 检查是否保留了段落分隔
    let lines: Vec<&str> = output.lines().collect();
    assert!(lines.iter().any(|line| line.is_empty())); // 应该有空行分隔段落
    
    Ok(())
}

// 测试不存在的文件
#[test]
fn test_fmt_nonexistent_file() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("fmt")
        .arg("/nonexistent/file/12345")
        .output()?;
    
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
    
    Ok(())
}