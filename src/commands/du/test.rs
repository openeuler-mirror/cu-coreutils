// src/commands/du/test.rs
use std::process::Command;
use tempfile::TempDir;
use std::fs::{self, File};
use std::io::Write;

// 辅助函数：运行 du 命令并捕获输出
fn run_du_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    // 运行命令并捕获输出
    let output = Command::new("target/debug/cu-coreutils")
        .arg("du")
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    // 读取输出内容
    let result = String::from_utf8(output.stdout)?;
    Ok(result)
}

// 测试辅助函数：创建测试目录结构
fn create_test_directory() -> Result<TempDir, Box<dyn std::error::Error>> {
    let temp_dir = TempDir::new()?;
    
    // 创建文件
    let mut file1 = File::create(temp_dir.path().join("file1.txt"))?;
    writeln!(file1, "Hello World")?; // 12 bytes
    
    let mut file2 = File::create(temp_dir.path().join("file2.txt"))?;
    writeln!(file2, "This is a test file with some content")?; // ~35 bytes
    
    // 创建子目录
    let subdir = temp_dir.path().join("subdir");
    fs::create_dir(&subdir)?;
    
    let mut file3 = File::create(subdir.join("file3.txt"))?;
    writeln!(file3, "Subdirectory file content")?; // ~25 bytes
    
    Ok(temp_dir)
}

// 测试基本磁盘使用统计
#[test]
fn test_du_basic() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = create_test_directory()?;
    let path = temp_dir.path().to_string_lossy();
    
    let output = run_du_command(&[&path])?;
    
    // 验证输出包含路径和大小信息
    assert!(output.contains(&*path)); // 使用 &* 将 Cow 转换为 &str
    assert!(output.contains("\t")); // 应该包含制表符分隔
    
    // 输出应该有多行（目录和子目录）
    let lines: Vec<&str> = output.trim().split('\n').collect();
    assert!(lines.len() >= 2);
    
    Ok(())
}

// 测试人类可读格式
#[test]
fn test_du_human_readable() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = create_test_directory()?;
    let path = temp_dir.path().to_string_lossy();
    
    let output = run_du_command(&["-H", &path])?;
    
    // 验证输出包含人类可读的单位
    assert!(output.contains("K") || output.contains("M") || output.contains("B"));
    assert!(output.contains(&*path)); // 使用 &* 将 Cow 转换为 &str
    
    Ok(())
}

// 测试汇总模式
#[test]
fn test_du_summarize() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = create_test_directory()?;
    let path = temp_dir.path().to_string_lossy();
    
    let output = run_du_command(&["-s", &path])?;
    
    // 汇总模式应该只有一行输出
    let lines: Vec<&str> = output.trim().split('\n').collect();
    assert_eq!(lines.len(), 1);
    assert!(output.contains(&*path)); // 使用 &* 将 Cow 转换为 &str
    
    Ok(())
}

// 测试同时使用汇总和人类可读格式
#[test]
fn test_du_summarize_human() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = create_test_directory()?;
    let path = temp_dir.path().to_string_lossy();
    
    let output = run_du_command(&["-s", "-H", &path])?;
    
    // 应该只有一行，且包含人类可读单位
    let lines: Vec<&str> = output.trim().split('\n').collect();
    assert_eq!(lines.len(), 1);
    assert!(output.contains("K") || output.contains("M") || output.contains("B"));
    assert!(output.contains(&*path)); // 使用 &* 将 Cow 转换为 &str
    
    Ok(())
}

// 测试多个路径
#[test]
fn test_du_multiple_paths() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = create_test_directory()?;
    let subdir = temp_dir.path().join("subdir");
    let subdir_path = subdir.to_string_lossy();
    let temp_dir_path = temp_dir.path().to_string_lossy();
    
    let output = run_du_command(&[&*temp_dir_path, &*subdir_path])?; // 使用 &* 转换
    
    // 应该包含两个路径的输出
    assert!(output.contains(&*temp_dir_path)); // 使用 &* 将 Cow 转换为 &str
    assert!(output.contains(&*subdir_path));   // 使用 &* 将 Cow 转换为 &str
    
    let lines: Vec<&str> = output.trim().split('\n').collect();
    assert!(lines.len() >= 3); // 至少两个路径的统计
    
    Ok(())
}

// 测试硬链接计数
#[test]
fn test_du_count_links() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = create_test_directory()?;
    let path = temp_dir.path().to_string_lossy();
    
    // 创建硬链接
    let original_file = temp_dir.path().join("file1.txt");
    let hardlink_file = temp_dir.path().join("file1_hardlink.txt");
    fs::hard_link(&original_file, &hardlink_file)?;
    
    let output_with_links = run_du_command(&["-l", &path])?;
    let output_without_links = run_du_command(&[&path])?;
    
    // 有硬链接计数时，总大小应该更大（因为重复计算）
    // 或者至少输出行数不同
    let _lines_with_links: Vec<&str> = output_with_links.trim().split('\n').collect();
    let _lines_without_links: Vec<&str> = output_without_links.trim().split('\n').collect();
    
    // 硬链接计数模式可能会有不同的输出
    assert_ne!(output_with_links, output_without_links);
    
    Ok(())
}

// 测试默认当前目录
#[test]
fn test_du_default_current_dir() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_du_command(&[])?;
    
    // 应该输出当前目录的信息
    assert!(output.contains("."));
    assert!(output.contains("\t"));
    
    Ok(())
}


// 测试空目录
#[test]
fn test_du_empty_directory() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = TempDir::new()?;
    let path = temp_dir.path().to_string_lossy();
    
    let output = run_du_command(&[&path])?;
    
    // 空目录应该有一些输出（至少目录本身）
    assert!(output.contains(&*path)); // 使用 &* 将 Cow 转换为 &str
    
    Ok(())
}

// 测试文件而不是目录
#[test]
fn test_du_single_file() -> Result<(), Box<dyn std::error::Error>> {
    let temp_dir = create_test_directory()?;
    let file_path = temp_dir.path().join("file1.txt");
    let file_path_str = file_path.to_string_lossy();
    
    let output = run_du_command(&[&*file_path_str])?; // 使用 &* 转换
    
    // 单个文件应该有一行输出
    let lines: Vec<&str> = output.trim().split('\n').collect();
    assert_eq!(lines.len(), 1);
    assert!(output.contains("file1.txt"));
    
    Ok(())
}