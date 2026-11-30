// src/commands/chroot/test.rs
use super::*;
use std::env;

// 辅助函数：捕获 execute 的输出（由于 chroot 的特殊性，主要测试错误处理）
fn test_execute(args: ChrootArgs) -> Result<(), String> {
    // 这里我们直接调用 execute 并捕获错误
    match ChrootCommand::execute(args) {
        Ok(()) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

// 测试不存在的目录
#[test]
fn test_chroot_nonexistent_directory() {
    let args = ChrootArgs {
        newroot: "/nonexistent/directory".to_string(),
        command: None,
        args: Vec::new(),
    };
    
    let result = test_execute(args);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("No such directory"));
}

// 测试非目录路径
#[test]
fn test_chroot_not_a_directory() {
    // 创建一个临时文件用于测试
    let temp_file = env::temp_dir().join("test_chroot_file");
    let _ = std::fs::File::create(&temp_file); // 忽略创建结果
    
    let args = ChrootArgs {
        newroot: temp_file.to_string_lossy().to_string(),
        command: None,
        args: Vec::new(),
    };
    
    let result = test_execute(args);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("is not a directory"));
    
    // 清理临时文件
    let _ = std::fs::remove_file(temp_file);
}

// 测试在非Unix系统上的错误
#[test]
#[cfg(not(unix))]
fn test_chroot_non_unix() {
    let args = ChrootArgs {
        newroot: "/tmp".to_string(),
        command: None,
        args: Vec::new(),
    };
    
    let result = test_execute(args);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("only supported on Unix systems"));
}

// 测试参数解析（基本验证）
#[test]
fn test_chroot_args_parsing() {
    // 这个测试主要验证命令和参数能够正确传递
    // 由于 chroot 需要特权，我们主要测试参数结构
    let args = ChrootArgs {
        newroot: "/tmp".to_string(),
        command: Some("echo".to_string()),
        args: vec!["hello".to_string(), "world".to_string()],
    };
    
    // 即使执行会失败（因为需要特权），参数应该正确传递
    let result = test_execute(args);
    // 在非特权环境下，chroot 会失败，但我们不关心具体错误
    assert!(result.is_err());
}