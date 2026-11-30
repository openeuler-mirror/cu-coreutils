// src/lib/fs/chgrp/test.rs
use super::*;
use tempfile::NamedTempFile;

// 辅助函数：获取当前用户有权限修改的测试组
fn get_test_group() -> String {
    // 尝试使用一些常见的系统组
    let test_groups = ["nobody", "nogroup", "users", "staff"];
    
    for group in test_groups.iter() {
        // 尝试创建一个临时文件并测试chgrp
        if let Ok(temp_file) = NamedTempFile::new() {
            let result = std::process::Command::new("chgrp")
                .arg(group)
                .arg(temp_file.path())
                .output();
            
            if result.is_ok() && result.unwrap().status.success() {
                return group.to_string();
            }
        }
    }
    
    // 如果没有可用的测试组，使用回退值
    "nobody".to_string()
}

// 辅助函数：验证文件的组
fn verify_group(path: &str, expected_group: &str) -> bool {
    let output = std::process::Command::new("ls")
        .arg("-l")
        .arg(path)
        .output()
        .unwrap();
    
    let output_str = String::from_utf8(output.stdout).unwrap();
    output_str.contains(expected_group)
}

// 测试基本 chgrp 功能
#[test]
fn test_chgrp_actually_changes_group() {
    let temp_file = NamedTempFile::new().unwrap();
    let test_group = get_test_group();
    
    let args = ChgrpArgs {
        files: vec![temp_file.path().to_str().unwrap().to_string()],
        group: test_group.clone(),
        recursive: false,
        silent: false,
    };
    
    // 执行 chgrp 命令
    let result = ChgrpCommand::execute(args);
    
    // 如果执行成功，验证组是否真的被修改
    if result.is_ok() {
        assert!(
            verify_group(temp_file.path().to_str().unwrap(), &test_group),
            "Group was not actually changed to {}",
            test_group
        );
    } else {
        // 如果失败，应该是权限错误
        let error_msg = result.unwrap_err().to_string();
        assert!(
            error_msg.contains("Permission denied") || 
            error_msg.contains("permission") ||
            error_msg.contains("Operation not permitted"),
            "Unexpected error: {}",
            error_msg
        );
    }
}

// 测试不存在的组（应该失败）
#[test]
fn test_chgrp_nonexistent_group() {
    let temp_file = NamedTempFile::new().unwrap();
    
    let args = ChgrpArgs {
        files: vec![temp_file.path().to_str().unwrap().to_string()],
        group: "nonexistent_group_12345".to_string(),
        recursive: false,
        silent: false,
    };
    
    // 应该失败，因为组不存在
    let result = ChgrpCommand::execute(args);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("group"));
}

// 测试静默模式下的错误处理
#[test]
fn test_chgrp_silent_mode() {
    let temp_file = NamedTempFile::new().unwrap();
    
    let args = ChgrpArgs {
        files: vec![temp_file.path().to_str().unwrap().to_string()],
        group: "nonexistent_group_12345".to_string(),
        recursive: false,
        silent: true,  // 静默模式，不应该返回错误
    };
    
    // 静默模式下，即使组不存在也不应该返回错误
    ChgrpCommand::execute(args).unwrap();
}

// 测试无效路径
#[test]
fn test_chgrp_invalid_path() {
    let args = ChgrpArgs {
        files: vec!["/invalid/path/that/does/not/exist".to_string()],
        group: "nobody".to_string(),
        recursive: false,
        silent: false,
    };
    
    // 应该失败，因为路径不存在
    let result = ChgrpCommand::execute(args);
    assert!(result.is_err());
}

// 测试递归选项的参数处理
#[test]
fn test_chgrp_recursive_option() {
    let temp_dir = tempfile::tempdir().unwrap();
    let test_group = get_test_group();
    
    let args = ChgrpArgs {
        files: vec![temp_dir.path().to_str().unwrap().to_string()],
        group: test_group,
        recursive: true,
        silent: false,
    };
    
    // 测试递归选项的执行流程
    let result = ChgrpCommand::execute(args);
    
    if let Err(e) = result {
        let error_msg = e.to_string();
        assert!(
            error_msg.contains("Permission denied") || 
            error_msg.contains("permission") ||
            error_msg.contains("Operation not permitted"),
            "Unexpected error: {}",
            error_msg
        );
    }
}

// 测试多个文件
#[test]
fn test_chgrp_multiple_files() {
    let file1 = NamedTempFile::new().unwrap();
    let file2 = NamedTempFile::new().unwrap();
    let test_group = get_test_group();
    
    let args = ChgrpArgs {
        files: vec![
            file1.path().to_str().unwrap().to_string(),
            file2.path().to_str().unwrap().to_string()
        ],
        group: test_group,
        recursive: false,
        silent: false,
    };
    
    let result = ChgrpCommand::execute(args);
    
    if let Err(e) = result {
        let error_msg = e.to_string();
        assert!(
            error_msg.contains("Permission denied") || 
            error_msg.contains("permission") ||
            error_msg.contains("Operation not permitted"),
            "Unexpected error: {}",
            error_msg
        );
    }
}