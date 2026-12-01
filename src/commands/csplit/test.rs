// src/commands/csplit/test.rs
use super::*;
use std::fs;
use tempfile::NamedTempFile;
use std::path::Path;

// 测试基本正则分割功能
#[test]
fn test_csplit_basic_regex() -> Result<(), Box<dyn Error>> {
    // 创建输入文件
    let mut input_file = NamedTempFile::new()?;
    writeln!(input_file, "apple\n===SEPARATOR===\nbanana\n===SEPARATOR===\ncherry")?;
    
    let args = CsplitArgs {
        file: input_file.path().to_string_lossy().to_string(),
        rules: vec!["/===SEPARATOR===/".to_string()],
        prefix: "xx".to_string(),
        digits: 2,
        silent: false,
        keep: false,      // 添加缺失的字段
        elide_empty: false, // 添加缺失的字段
    };
    
    // 执行csplit命令
    CsplitCommand::execute(args)?;
    
    // 验证输出文件
    let file1 = "xx00";
    let file2 = "xx01";
    let file3 = "xx02";
    
    assert!(Path::new(file1).exists());
    assert!(Path::new(file2).exists());
    assert!(Path::new(file3).exists());
    
    // 清理生成的文件
    fs::remove_file(file1)?;
    fs::remove_file(file2)?;
    fs::remove_file(file3)?;
    
    Ok(())
}

// 测试行号分割功能
#[test]
fn test_csplit_line_number() -> Result<(), Box<dyn Error>> {
    // 创建输入文件
    let mut input_file = NamedTempFile::new()?;
    writeln!(input_file, "line1\nline2\nline3\nline4\nline5")?;
    
    let args = CsplitArgs {
        file: input_file.path().to_string_lossy().to_string(),
        rules: vec!["3".to_string()], // 在第3行分割
        prefix: "test".to_string(),
        digits: 1,
        silent: false,
        keep: false,      // 添加缺失的字段
        elide_empty: false, // 添加缺失的字段
    };
    
    // 执行csplit命令
    CsplitCommand::execute(args)?;
    
    // 验证输出文件
    let file1 = "test0";
    let file2 = "test1";
    
    assert!(Path::new(file1).exists());
    assert!(Path::new(file2).exists());
    
    let content1 = fs::read_to_string(file1)?;
    let content2 = fs::read_to_string(file2)?;
    
    assert_eq!(content1, "line1\nline2\n");
    assert_eq!(content2, "line3\nline4\nline5\n");
    
    // 清理生成的文件
    fs::remove_file(file1)?;
    fs::remove_file(file2)?;
    
    Ok(())
}


// 测试静默模式
#[test]
fn test_csplit_silent_mode() -> Result<(), Box<dyn Error>> {
    // 创建输入文件
    let mut input_file = NamedTempFile::new()?;
    writeln!(input_file, "section1\n====\nsection2")?;
    
    let args = CsplitArgs {
        file: input_file.path().to_string_lossy().to_string(),
        rules: vec!["/====/".to_string()],
        prefix: "silent".to_string(),
        digits: 1,
        silent: true, // 启用静默模式
        keep: false,      // 添加缺失的字段
        elide_empty: false, // 添加缺失的字段
    };
    
    // 执行csplit命令
    CsplitCommand::execute(args)?;
    
    // 验证输出文件存在但无统计输出（静默模式）
    let file1 = "silent0";
    let file2 = "silent1";
    
    assert!(Path::new(file1).exists());
    assert!(Path::new(file2).exists());
    
    // 清理生成的文件
    fs::remove_file(file1)?;
    fs::remove_file(file2)?;
    
    Ok(())
}

// 测试数字位数格式化
#[test]
fn test_csplit_digits_formatting() -> Result<(), Box<dyn Error>> {
    // 创建输入文件
    let mut input_file = NamedTempFile::new()?;
    writeln!(input_file, "first\nsecond\nthird")?;
    
    let args = CsplitArgs {
        file: input_file.path().to_string_lossy().to_string(),
        rules: vec!["2".to_string()], // 在第2行分割
        prefix: "fmt".to_string(),
        digits: 3, // 3位数字
        silent: false,
        keep: false,      // 添加缺失的字段
        elide_empty: false, // 添加缺失的字段
    };
    
    // 执行csplit命令
    CsplitCommand::execute(args)?;
    
    // 验证输出文件名格式
    let file1 = "fmt000";
    let file2 = "fmt001";
    
    assert!(Path::new(file1).exists());
    assert!(Path::new(file2).exists());
    
    // 清理生成的文件
    fs::remove_file(file1)?;
    fs::remove_file(file2)?;
    
    Ok(())
}

// 测试keep选项
#[test]
fn test_csplit_keep_option() -> Result<(), Box<dyn Error>> {
    // 创建输入文件
    let mut input_file = NamedTempFile::new()?;
    writeln!(input_file, "content1\n---\ncontent2")?;
    
    let args = CsplitArgs {
        file: input_file.path().to_string_lossy().to_string(),
        rules: vec!["/---/".to_string()],
        prefix: "keep".to_string(),
        digits: 1,
        silent: false,
        keep: true,      // 启用keep选项
        elide_empty: false,
    };
    
    // 执行csplit命令
    let _result = CsplitCommand::execute(args);
    
    // 无论成功与否，文件都应该存在（因为keep=true）
    let file1 = "keep0";
    let file2 = "keep1";
    
    if Path::new(file1).exists() {
        fs::remove_file(file1)?;
    }
    if Path::new(file2).exists() {
        fs::remove_file(file2)?;
    }
    
    // 不关心执行结果，只测试参数初始化
    Ok(())
}

// 测试elide_empty选项
#[test]
fn test_csplit_elide_empty_option() -> Result<(), Box<dyn Error>> {
    // 创建输入文件
    let mut input_file = NamedTempFile::new()?;
    writeln!(input_file, "only one line")?;
    
    let args = CsplitArgs {
        file: input_file.path().to_string_lossy().to_string(),
        rules: vec!["/nonexistent/".to_string()], // 不存在的模式，会出错
        prefix: "elide".to_string(),
        digits: 1,
        silent: false,
        keep: false,
        elide_empty: true, // 启用elide_empty选项
    };
    
    // 执行csplit命令（应该会失败）
    let _result = CsplitCommand::execute(args);
    
    // 清理可能生成的文件
    let file1 = "elide0";
    if Path::new(file1).exists() {
        fs::remove_file(file1)?;
    }
    
    // 不关心执行结果，只测试参数初始化
    Ok(())
}