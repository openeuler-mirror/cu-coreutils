// src/commands/cp/test.rs
use super::*;
use std::fs;
use tempfile::{NamedTempFile, TempDir};

// 测试基本文件复制功能
#[test]
fn test_cp_basic_file() -> Result<(), Box<dyn Error>> {
    // 创建源文件
    let mut source_file = NamedTempFile::new()?;
    writeln!(source_file, "test content")?;
    
    // 创建目标文件路径
    let dest_dir = TempDir::new()?;
    let dest_path = dest_dir.path().join("copied_file.txt");
    
    let args = CpArgs {
        sources: vec![source_file.path().to_string_lossy().to_string()],
        destination: dest_path.to_string_lossy().to_string(),
        interactive: false,
        force: false,
        recursive: false,
        preserve: false,
    };
    
    // 执行复制命令
    CpCommand::execute(args)?;
    
    // 验证文件是否复制成功
    assert!(dest_path.exists());
    let content = fs::read_to_string(&dest_path)?;
    assert_eq!(content.trim(), "test content");
    
    Ok(())
}

// 测试复制到目录
#[test]
fn test_cp_to_directory() -> Result<(), Box<dyn Error>> {
    // 创建源文件
    let mut source_file = NamedTempFile::new()?;
    writeln!(source_file, "directory test")?;
    
    // 创建目标目录
    let dest_dir = TempDir::new()?;
    
    let args = CpArgs {
        sources: vec![source_file.path().to_string_lossy().to_string()],
        destination: dest_dir.path().to_string_lossy().to_string(),
        interactive: false,
        force: false,
        recursive: false,
        preserve: false,
    };
    
    // 执行复制命令
    CpCommand::execute(args)?;
    
    // 验证文件是否复制到目录中
    let dest_file = dest_dir.path().join(source_file.path().file_name().unwrap());
    assert!(dest_file.exists());
    let content = fs::read_to_string(&dest_file)?;
    assert_eq!(content.trim(), "directory test");
    
    Ok(())
}

// 测试强制覆盖
#[test]
fn test_cp_force_overwrite() -> Result<(), Box<dyn Error>> {
    // 创建源文件
    let mut source_file = NamedTempFile::new()?;
    writeln!(source_file, "new content")?;
    
    // 创建已存在的目标文件
    let mut dest_file = NamedTempFile::new()?;
    writeln!(dest_file, "old content")?;
    
    let args = CpArgs {
        sources: vec![source_file.path().to_string_lossy().to_string()],
        destination: dest_file.path().to_string_lossy().to_string(),
        interactive: false,
        force: true,  // 启用强制覆盖
        recursive: false,
        preserve: false,
    };
    
    // 执行复制命令
    CpCommand::execute(args)?;
    
    // 验证文件内容已被覆盖
    let content = fs::read_to_string(dest_file.path())?;
    assert_eq!(content.trim(), "new content");
    
    Ok(())
}

// 测试复制多个文件到目录
#[test]
fn test_cp_multiple_files() -> Result<(), Box<dyn Error>> {
    // 创建多个源文件
    let mut file1 = NamedTempFile::new()?;
    writeln!(file1, "file1 content")?;
    
    let mut file2 = NamedTempFile::new()?;
    writeln!(file2, "file2 content")?;
    
    // 创建目标目录
    let dest_dir = TempDir::new()?;
    
    let args = CpArgs {
        sources: vec![
            file1.path().to_string_lossy().to_string(),
            file2.path().to_string_lossy().to_string(),
        ],
        destination: dest_dir.path().to_string_lossy().to_string(),
        interactive: false,
        force: false,
        recursive: false,
        preserve: false,
    };
    
    // 执行复制命令
    CpCommand::execute(args)?;
    
    // 验证两个文件都复制成功
    let dest_file1 = dest_dir.path().join(file1.path().file_name().unwrap());
    let dest_file2 = dest_dir.path().join(file2.path().file_name().unwrap());
    
    assert!(dest_file1.exists());
    assert!(dest_file2.exists());
    
    let content1 = fs::read_to_string(&dest_file1)?;
    let content2 = fs::read_to_string(&dest_file2)?;
    
    assert_eq!(content1.trim(), "file1 content");
    assert_eq!(content2.trim(), "file2 content");
    
    Ok(())
}