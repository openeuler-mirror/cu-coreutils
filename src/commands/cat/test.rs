// src/commands/cat/test.rs
use super::*;
use std::io::Write;
use tempfile::NamedTempFile;

// 测试 process_file 函数（核心逻辑）
#[test]
fn test_process_file_basic() {
    let input = "hello\nworld";
    let mut reader = std::io::Cursor::new(input.as_bytes());
    let mut writer = Vec::new();
    let args = CatArgs {
        files: vec![],
        number: false,
        number_nonblank: false,
        show_ends: false,
        show_tabs: false,
        show_nonprinting: false,
        squeeze_blank: false,
    };
    
    process_file(&mut reader, &mut writer, &args).unwrap();
    
    let output = String::from_utf8(writer).unwrap();
    assert_eq!(output, "hello\nworld\n");
}

// 测试带行号的功能
#[test]
fn test_process_file_with_number() {
    let input = "hello\nworld";
    let mut reader = std::io::Cursor::new(input.as_bytes());
    let mut writer = Vec::new();
    let args = CatArgs {
        files: vec![],
        number: true,
        number_nonblank: false,
        show_ends: false,
        show_tabs: false,
        show_nonprinting: false,
        squeeze_blank: false,
    };
    
    process_file(&mut reader, &mut writer, &args).unwrap();
    
    let output = String::from_utf8(writer).unwrap();
    assert!(output.contains("1\thello"));
    assert!(output.contains("2\tworld"));
}

// 测试文件存在性检查
#[test]
fn test_cat_file_existence() {
    let mut temp_file = NamedTempFile::new().unwrap();
    temp_file.write_all(b"test content").unwrap();
    
    let args = CatArgs {
        files: vec![temp_file.path().to_str().unwrap().to_string()],
        number: false,
        number_nonblank: false,
        show_ends: false,
        show_tabs: false,
        show_nonprinting: false,
        squeeze_blank: false,
    };
    
    // 应该成功执行而不panic
    CatCommand::execute(args).unwrap();
}

// 测试不存在的文件（应该输出错误但继续执行）
#[test]
fn test_cat_nonexistent_file() {
    let args = CatArgs {
        files: vec!["nonexistent.txt".to_string()],
        number: false,
        number_nonblank: false,
        show_ends: false,
        show_tabs: false,
        show_nonprinting: false,
        squeeze_blank: false,
    };
    
    // 应该不会panic，会输出错误信息但继续执行
    CatCommand::execute(args).unwrap();
}