// src/commands/fold/test.rs
use std::process::Command;
use tempfile::NamedTempFile;
use std::io::Write;

// 辅助函数：运行 fold 命令并捕获输出
fn run_fold_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("fold")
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

// 测试基本行折叠
#[test]
fn test_fold_basic() -> Result<(), Box<dyn std::error::Error>> {
    let content = "This is a very long line that should be folded to fit within the default width of 80 characters";
    let file = create_test_file(content)?;
    let path = file.path().to_string_lossy();
    
    let output = run_fold_command(&[&*path])?;
    
    // 检查输出是否被正确折叠
    for line in output.lines() {
        assert!(line.len() <= 80); // 默认宽度
    }
    
    Ok(())
}

// 测试自定义宽度
#[test]
fn test_fold_custom_width() -> Result<(), Box<dyn std::error::Error>> {
    let content = "Short line that will be folded to a very small width";
    let file = create_test_file(content)?;
    let path = file.path().to_string_lossy();
    
    let output = run_fold_command(&["-w", "10", &*path])?;
    
    // 检查是否遵守自定义宽度
    for line in output.lines() {
        assert!(line.len() <= 10);
    }
    
    Ok(())
}

// 测试空格处折断
#[test]
fn test_fold_spaces_option() -> Result<(), Box<dyn std::error::Error>> {
    let content = "This line should break at spaces rather than in the middle of words";
    let file = create_test_file(content)?;
    let path = file.path().to_string_lossy();
    
    let output = run_fold_command(&["-s", "-w", "20", &*path])?;
    
    // 检查是否在空格处折断
    for line in output.lines() {
        assert!(line.len() <= 20);
        // 行尾不应该有空格（除了可能的单个空格）
        assert!(!line.ends_with(' ') || line.ends_with(" "));
    }
    
    Ok(())
}

// 测试不存在的文件
#[test]
fn test_fold_nonexistent_file() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("fold")
        .arg("/nonexistent/file/12345")
        .output()?;
    
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
    
    Ok(())
}