// src/commands/comm/test.rs
use super::*;
use std::io::Write;
use tempfile::NamedTempFile;
use std::process::Command;

// 辅助函数：运行 comm 命令并捕获输出
fn run_comm_command(args: &CommArgs) -> Result<String, Box<dyn Error>> {
    // 创建临时文件来存储输出
    let output_file = NamedTempFile::new()?;
    let _output_path = output_file.path();
    
    // 构建命令行参数
    let mut cmd_args = Vec::new();
    cmd_args.push("comm".to_string());
    
    if args.suppress_col1 {
        cmd_args.push("--suppress-col1".to_string());
    }
    if args.suppress_col2 {
        cmd_args.push("--suppress-col2".to_string());
    }
    if args.suppress_col3 {
        cmd_args.push("--suppress-col3".to_string());
    }
    if args.check {
        cmd_args.push("--check".to_string());
    }
    
    cmd_args.push(args.file1.clone());
    cmd_args.push(args.file2.clone());
    
    // 运行命令并将输出重定向到文件
    let output = Command::new("target/debug/cu-coreutils")
        .args(&cmd_args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    // 读取输出内容
    let result = String::from_utf8(output.stdout)?;
    Ok(result)
}

// 测试基本功能 - 两个文件有共同行和独有行
#[test]
fn test_comm_basic() -> Result<(), Box<dyn Error>> {
    let mut file1 = NamedTempFile::new()?;
    writeln!(file1, "apple\nbanana\ncherry")?;
    
    let mut file2 = NamedTempFile::new()?;
    writeln!(file2, "banana\ndate\nfig")?;
    
    let args = CommArgs {
        file1: file1.path().to_string_lossy().to_string(),
        file2: file2.path().to_string_lossy().to_string(),
        suppress_col1: false,
        suppress_col2: false,
        suppress_col3: false,
        check: false,
    };
    
    // 直接通过命令行调用验证输出内容
    let result = run_comm_command(&args)?;
    let lines: Vec<&str> = result.trim().split('\n').collect();
    
    assert_eq!(lines.len(), 5);
    assert_eq!(lines[0], "apple");        // 只在文件1
    assert_eq!(lines[1], "\t\tbanana");       // 只在文件2（带制表符）
    assert_eq!(lines[2], "cherry");   // 共同行（带两个制表符）
    assert_eq!(lines[3], "\tdate");        // 只在文件2
    
    Ok(())
}

// 测试空文件
#[test]
fn test_comm_empty_files() -> Result<(), Box<dyn Error>> {
    let mut file1 = NamedTempFile::new()?;
    writeln!(file1, "content")?;
    
    let file2 = NamedTempFile::new()?;
    // 空文件
    
    let args = CommArgs {
        file1: file1.path().to_string_lossy().to_string(),
        file2: file2.path().to_string_lossy().to_string(),
        suppress_col1: false,
        suppress_col2: false,
        suppress_col3: false,
        check: false,
    };
    
    // 直接通过命令行调用验证输出内容
    let result = run_comm_command(&args)?;
    let lines: Vec<&str> = result.trim().split('\n').collect();
    
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0], "content");
    
    Ok(())
}

// 测试完全相同文件
#[test]
fn test_comm_identical_files() -> Result<(), Box<dyn Error>> {
    let mut file1 = NamedTempFile::new()?;
    writeln!(file1, "line1\nline2\nline3")?;
    
    let mut file2 = NamedTempFile::new()?;
    writeln!(file2, "line1\nline2\nline3")?;
    
    let args = CommArgs {
        file1: file1.path().to_string_lossy().to_string(),
        file2: file2.path().to_string_lossy().to_string(),
        suppress_col1: false,
        suppress_col2: false,
        suppress_col3: false,
        check: false,
    };
    
    // 直接通过命令行调用验证输出内容
    let result = run_comm_command(&args)?;
    let lines: Vec<&str> = result.trim().split('\n').collect();
    
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0], "line1");
    assert_eq!(lines[1], "\t\tline2");
    assert_eq!(lines[2], "\t\tline3");
    
    Ok(())
}