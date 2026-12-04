// src/commands/join/test.rs
use std::process::Command;
use tempfile::NamedTempFile;
use std::io::Write;

// 辅助函数：运行 join 命令并捕获输出
fn run_join_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("join")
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

// 测试基本连接功能
#[test]
fn test_join_basic() -> Result<(), Box<dyn std::error::Error>> {
    let file1 = create_test_file("1 apple\n2 banana\n3 cherry")?;
    let file2 = create_test_file("1 red\n2 yellow\n3 red")?;
    
    let path1 = file1.path().to_string_lossy();
    let path2 = file2.path().to_string_lossy();
    
    let output = run_join_command(&[&*path1, &*path2])?;
    
    // 应该基于第一个字段连接
    assert!(output.contains("1 apple red"));
    assert!(output.contains("2 banana yellow"));
    assert!(output.contains("3 cherry red"));
    
    Ok(())
}
