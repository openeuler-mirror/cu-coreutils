// src/commands/expand/test.rs
use std::process::Command;
use tempfile::NamedTempFile;
use std::io::Write;

// 辅助函数：运行 expand 命令并捕获输出
fn run_expand_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    // 运行命令并捕获输出
    let output = Command::new("target/debug/cu-coreutils")
        .arg("expand")
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    // 读取输出内容
    let result = String::from_utf8(output.stdout)?;
    Ok(result)
}

// 创建测试文件
fn create_test_file(content: &str) -> Result<NamedTempFile, Box<dyn std::error::Error>> {
    let mut file = NamedTempFile::new()?;
    write!(file, "{}", content)?;
    Ok(file)
}

// 测试基本制表符扩展
#[test]
fn test_expand_basic() -> Result<(), Box<dyn std::error::Error>> {
    let file = create_test_file("hello\tworld\n\tindented\n")?;
    let path = file.path().to_string_lossy();
    
    let output = run_expand_command(&[&*path])?;
    
    // 默认8个空格制表位
    assert_eq!(output, "hello   world\n        indented\n");
    
    Ok(())
}


// 测试多个文件
#[test]
fn test_expand_multiple_files() -> Result<(), Box<dyn std::error::Error>> {
    let file1 = create_test_file("file1\tcontent\n")?;
    let file2 = create_test_file("file2\tcontent\n")?;
    let path1 = file1.path().to_string_lossy();
    let path2 = file2.path().to_string_lossy();
    
    let output = run_expand_command(&[&*path1, &*path2])?;
    
    // 应该处理两个文件
    assert!(output.contains("file1   content"));
    assert!(output.contains("file2   content"));
    
    Ok(())
}

// 测试标准输入
#[test]
fn test_expand_stdin() -> Result<(), Box<dyn std::error::Error>> {
    // 使用echo命令通过管道测试stdin
    let output = Command::new("sh")
        .arg("-c")
        .arg("echo 'hello\tworld' | target/debug/cu-coreutils expand")
        .output()?;
    
    let result = String::from_utf8(output.stdout)?;
    assert_eq!(result.trim(), "hello   world");
    
    Ok(())
}

// 测试空文件
#[test]
fn test_expand_empty_file() -> Result<(), Box<dyn std::error::Error>> {
    let file = create_test_file("")?;
    let path = file.path().to_string_lossy();
    
    let output = run_expand_command(&[&*path])?;
    assert_eq!(output, "");
    
    Ok(())
}

// 测试没有制表符的文件
#[test]
fn test_expand_no_tabs() -> Result<(), Box<dyn std::error::Error>> {
    let file = create_test_file("hello world\nno tabs here\n")?;
    let path = file.path().to_string_lossy();
    
    let output = run_expand_command(&[&*path])?;
    assert_eq!(output, "hello world\nno tabs here\n");
    
    Ok(())
}

// 测试复杂的制表位设置
#[test]
fn test_expand_complex_tabstops() -> Result<(), Box<dyn std::error::Error>> {
    let file = create_test_file("a\tb\tc\td\te\n")?;
    let path = file.path().to_string_lossy();
    
    // 测试不规则的制表位
    let output = run_expand_command(&["-t", "2,6,10", &*path])?;
    assert_eq!(output, "a b   c   d e\n");
    
    Ok(())
}

// 测试制表符在行尾
#[test]
fn test_expand_tab_at_end() -> Result<(), Box<dyn std::error::Error>> {
    let file = create_test_file("text\t\nend\t")?;
    let path = file.path().to_string_lossy();
    
    let output = run_expand_command(&[&*path])?;
    assert_eq!(output, "text    \nend     ");
    
    Ok(())
}

// 测试多个连续制表符
#[test]
fn test_expand_multiple_tabs() -> Result<(), Box<dyn std::error::Error>> {
    let file = create_test_file("\t\tdouble\tindented\n")?;
    let path = file.path().to_string_lossy();
    
    let output = run_expand_command(&[&*path])?;
    assert_eq!(output, "                double  indented\n");
    
    Ok(())
}