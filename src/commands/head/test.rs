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
fn test_head_default_lines() -> Result<(), Box<dyn std::error::Error>> {
    let content = "line1\nline2\nline3\nline4\nline5\nline6\nline7\nline8\nline9\nline10\nline11\n";
    let file = create_test_file(content)?;
    let path = file.path().to_string_lossy();
    
    let output = run_head_command(&[&*path])?;
    
    // 默认应该输出前10行
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 10);
    assert_eq!(lines[0], "line1");
    assert_eq!(lines[9], "line10");
    
    Ok(())
}

// 测试自定义行数
#[test]
fn test_head_custom_lines() -> Result<(), Box<dyn std::error::Error>> {
    let content = "line1\nline2\nline3\nline4\nline5\n";
    let file = create_test_file(content)?;
    let path = file.path().to_string_lossy();
    
    let output = run_head_command(&["-n", "3", &*path])?;
    
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0], "line1");
    assert_eq!(lines[2], "line3");
    
    Ok(())
}

// 测试字节模式
#[test]
fn test_head_bytes() -> Result<(), Box<dyn std::error::Error>> {
    let content = "abcdefghijklmnopqrstuvwxyz";
    let file = create_test_file(content)?;
    let path = file.path().to_string_lossy();
    
    let output = run_head_command(&["-c", "5", &*path])?;
    
    assert_eq!(output.trim(), "abcde");
    
    Ok(())
}


// 测试不存在的文件
#[test]
fn test_head_nonexistent_file() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("head")
        .arg("/nonexistent/file/12345")
        .output()?;
    
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
    
    Ok(())
}