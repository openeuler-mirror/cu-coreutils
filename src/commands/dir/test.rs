// src/commands/dir/test.rs
use super::*;
use std::io::Write;
use tempfile::TempDir;
use std::process::Command;
use std::fs::{self, File};

// 辅助函数：运行 dir 命令并捕获输出
fn run_dir_command(args: &DirArgs) -> Result<String, Box<dyn std::error::Error>> {
    // 构建命令行参数
    let mut cmd_args = Vec::new();
    cmd_args.push("dir".to_string());
    
    if args.all {
        cmd_args.push("-a".to_string());
    }
    if args.long {
        cmd_args.push("-l".to_string());
    }
    if args.time {
        cmd_args.push("-t".to_string());
    }
    if args.reverse {
        cmd_args.push("-r".to_string());
    }
    if args.directory {
        cmd_args.push("-d".to_string());
    }
    if args.recursive {
        cmd_args.push("-R".to_string());
    }
    if args.human_readable {
        cmd_args.push("-H".to_string());
    }
    if args.inode {
        cmd_args.push("-i".to_string());
    }
    if args.size {
        cmd_args.push("-S".to_string());
    }
    if args.sort_extension {
        cmd_args.push("-X".to_string());
    }
    
    cmd_args.push(args.path.clone());
    
    // 运行命令并捕获输出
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

// 测试辅助函数：创建临时目录结构
fn create_test_directory() -> Result<TempDir, Box<dyn std::error::Error>> {
    let temp_dir = TempDir::new()?;
    
    // 创建文件
    let mut file1 = File::create(temp_dir.path().join("test1.txt"))?;
    writeln!(file1, "Hello World")?;
    
    let mut file2 = File::create(temp_dir.path().join("test2.rs"))?;
    writeln!(file2, "fn main() {{}}")?;
    
    // 创建子目录
    fs::create_dir(temp_dir.path().join("subdir"))?;
    let mut file3 = File::create(temp_dir.path().join("subdir/file3.txt"))?;
    writeln!(file3, "Subdirectory file")?;
    
    // 创建隐藏文件
    let mut hidden_file = File::create(temp_dir.path().join(".hidden"))?;
    writeln!(hidden_file, "Hidden content")?;
    
    Ok(temp_dir)
}

// 测试基本目录列表功能
#[test]
fn test_dir_basic_listing() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = create_test_directory()?;
    
    let args = DirArgs {
        path: temp_dir.path().to_string_lossy().to_string(),
        all: false,
        long: false,
        time: false,
        reverse: false,
        directory: false,
        recursive: false,
        human_readable: false,
        inode: false,
        size: false,
        sort_extension: false,
    };
    
    let output = run_dir_command(&args)?;
    
    // 验证输出包含预期的文件
    assert!(output.contains("test1.txt"));
    assert!(output.contains("test2.rs"));
    assert!(output.contains("subdir"));
    // 验证不包含隐藏文件
    assert!(!output.contains(".hidden"));
    
    Ok(())
}

// 测试显示所有文件（包括隐藏文件）
#[test]
fn test_dir_show_all() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = create_test_directory()?;
    
    let args = DirArgs {
        path: temp_dir.path().to_string_lossy().to_string(),
        all: true,
        long: false,
        time: false,
        reverse: false,
        directory: false,
        recursive: false,
        human_readable: false,
        inode: false,
        size: false,
        sort_extension: false,
    };
    
    let output = run_dir_command(&args)?;
    
    // 验证输出包含隐藏文件
    assert!(output.contains(".hidden"));
    
    Ok(())
}

// 测试长格式显示
#[test]
fn test_dir_long_format() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = create_test_directory()?;
    
    let args = DirArgs {
        path: temp_dir.path().to_string_lossy().to_string(),
        all: false,
        long: true,
        time: false,
        reverse: false,
        directory: false,
        recursive: false,
        human_readable: false,
        inode: false,
        size: false,
        sort_extension: false,
    };
    
    let output = run_dir_command(&args)?;
    
    // 验证长格式输出包含权限信息
    assert!(output.contains("rw"));
    // 验证包含文件大小信息
    assert!(output.contains("12")); // Hello World + newline = 12 bytes
    
    Ok(())
}

// 测试空目录
#[test]
fn test_dir_empty_directory() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = TempDir::new()?;
    
    let args = DirArgs {
        path: temp_dir.path().to_string_lossy().to_string(),
        all: false,
        long: false,
        time: false,
        reverse: false,
        directory: false,
        recursive: false,
        human_readable: false,
        inode: false,
        size: false,
        sort_extension: false,
    };
    
    let output = run_dir_command(&args)?;
    
    // 空目录应该只有换行符或者空输出
    assert!(output.trim().is_empty() || output.ends_with('\n'));
    
    Ok(())
}