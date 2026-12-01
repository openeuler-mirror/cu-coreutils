// src/commands/dirname/test.rs
use std::process::Command;

// 辅助函数：运行 dirname 命令并捕获输出
fn run_dirname_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    // 运行命令并捕获输出
    let output = Command::new("target/debug/cu-coreutils")
        .arg("dirname")
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    // 读取输出内容
    let result = String::from_utf8(output.stdout)?;
    Ok(result)
}

// 测试基本路径处理
#[test]
fn test_dirname_basic() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_dirname_command(&["/usr/bin/ls"])?;
    assert_eq!(output.trim(), "/usr/bin");
    
    let output = run_dirname_command(&["/home/user/file.txt"])?;
    assert_eq!(output.trim(), "/home/user");
    
    let output = run_dirname_command(&["relative/path/file"])?;
    assert_eq!(output.trim(), "relative/path");
    
    Ok(())
}

// 测试多个路径参数
#[test]
fn test_dirname_multiple_paths() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_dirname_command(&["/usr/bin/ls", "/var/log/system.log"])?;
    let lines: Vec<&str> = output.trim().split('\n').collect();
    
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "/usr/bin");
    assert_eq!(lines[1], "/var/log");
    
    Ok(())
}

// 测试零终止输出
#[test]
fn test_dirname_zero_terminated() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_dirname_command(&["-z", "/usr/bin/ls"])?;
    assert!(output.ends_with('\0'));
    assert_eq!(output.trim_end_matches('\0'), "/usr/bin");
    
    // 测试多个路径的零终止
    let output = run_dirname_command(&["-z", "/usr/bin/ls", "/var/log/system.log"])?;
    let parts: Vec<&str> = output.split('\0').collect();
    assert_eq!(parts.len(), 3); // 两个路径 + 最后一个空字符串
    assert_eq!(parts[0], "/usr/bin");
    assert_eq!(parts[1], "/var/log");
    
    Ok(())
}

// 测试边界情况
#[test]
fn test_dirname_edge_cases() -> Result<(), Box<dyn std::error::Error>> {
    // 根目录
    let output = run_dirname_command(&["/usr"])?;
    assert_eq!(output.trim(), "/");
    
    let output = run_dirname_command(&["/"])?;
    assert_eq!(output.trim(), ".");
    
    // 当前目录
    let output = run_dirname_command(&["file.txt"])?;
    assert_eq!(output.trim(), ".");
    
    let output = run_dirname_command(&["./file.txt"])?;
    assert_eq!(output.trim(), ".");
    
    // 空路径（应该输出当前目录）
    let output = run_dirname_command(&[""])?;
    assert_eq!(output.trim(), ".");
    
    Ok(())
}

// 测试相对路径
#[test]
fn test_dirname_relative_paths() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_dirname_command(&["../parent/file.txt"])?;
    assert_eq!(output.trim(), "../parent");
    
    let output = run_dirname_command(&["../../grandparent/file.txt"])?;
    assert_eq!(output.trim(), "../../grandparent");
    
    let output = run_dirname_command(&["./current/file.txt"])?;
    assert_eq!(output.trim(), "./current");
    
    Ok(())
}

// 测试文件名只有一层
#[test]
fn test_dirname_single_level() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_dirname_command(&["filename"])?;
    assert_eq!(output.trim(), ".");
    
    let output = run_dirname_command(&[".hidden"])?;
    assert_eq!(output.trim(), ".");
    
    Ok(())
}

// 测试混合路径类型
#[test]
fn test_dirname_mixed_paths() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_dirname_command(&[
        "/absolute/path/file.txt",
        "relative/path/file.txt",
        "singlefile",
        "/rootfile"
    ])?;
    
    let lines: Vec<&str> = output.trim().split('\n').collect();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0], "/absolute/path");
    assert_eq!(lines[1], "relative/path");
    assert_eq!(lines[2], ".");
    assert_eq!(lines[3], "/");
    
    Ok(())
}

// 测试带特殊字符的路径
#[test]
fn test_dirname_special_chars() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_dirname_command(&["path with spaces/file.txt"])?;
    assert_eq!(output.trim(), "path with spaces");
    
    let output = run_dirname_command(&["path-with-dashes/file.txt"])?;
    assert_eq!(output.trim(), "path-with-dashes");
    
    let output = run_dirname_command(&["path_with_underscores/file.txt"])?;
    assert_eq!(output.trim(), "path_with_underscores");
    
    Ok(())
}