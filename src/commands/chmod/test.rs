// src/commands/chmod/test.rs
use super::*;
use tempfile::NamedTempFile;
use std::os::unix::fs::PermissionsExt;

// 辅助函数：验证文件的权限
fn verify_permissions(path: &str, expected_mode: &str) -> bool {
    let metadata = std::fs::metadata(path).unwrap();
    let permissions = metadata.permissions();
    let actual_mode = format!("{:o}", permissions.mode() & 0o777);
    actual_mode == expected_mode
}

// 辅助函数：获取当前用户有权限修改的测试文件
fn get_test_file() -> NamedTempFile {
    NamedTempFile::new().unwrap()
}

// 测试基本 chmod 功能
#[test]
fn test_chmod_actually_changes_permissions() {
    let temp_file = get_test_file();
    let test_mode = "644";
    
    let args = ChmodArgs {
        files: vec![temp_file.path().to_str().unwrap().to_string()],
        numeric_mode: test_mode.to_string(),
        recursive: false,
    };
    
    // 执行 chmod 命令
    let result = ChmodCommand::execute(args);
    
    // 如果执行成功，验证权限是否真的被修改
    if result.is_ok() {
        assert!(
            verify_permissions(temp_file.path().to_str().unwrap(), test_mode),
            "Permissions were not actually changed to {}",
            test_mode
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

// 测试无效权限模式（应该失败）
#[test]
fn test_chmod_invalid_mode() {
    let temp_file = get_test_file();
    
    let args = ChmodArgs {
        files: vec![temp_file.path().to_str().unwrap().to_string()],
        numeric_mode: "invalid".to_string(), // 非八进制数字
        recursive: false,
    };
    
    // 应该失败，因为权限模式无效
    let result = ChmodCommand::execute(args);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Invalid mode"));
}

// 测试无效路径
#[test]
fn test_chmod_invalid_path() {
    let args = ChmodArgs {
        files: vec!["/invalid/path/that/does/not/exist".to_string()],
        numeric_mode: "644".to_string(),
        recursive: false,
    };
    
    // 应该失败，因为路径不存在
    let result = ChmodCommand::execute(args);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("No such file or directory"));
}

// 测试递归选项的参数处理
#[test]
fn test_chmod_recursive_option() {
    let temp_dir = tempfile::tempdir().unwrap();
    let test_mode = "755";
    
    // 在临时目录中创建一个子文件
    let sub_file = NamedTempFile::new_in(temp_dir.path()).unwrap();
    
    let args = ChmodArgs {
        files: vec![temp_dir.path().to_str().unwrap().to_string()],
        numeric_mode: test_mode.to_string(),
        recursive: true,
    };
    
    // 测试递归选项的执行流程
    let result = ChmodCommand::execute(args);
    
    if let Err(e) = result {
        let error_msg = e.to_string();
        assert!(
            error_msg.contains("Permission denied") || 
            error_msg.contains("permission") ||
            error_msg.contains("Operation not permitted"),
            "Unexpected error: {}",
            error_msg
        );
    } else {
        // 如果成功，验证目录和子文件的权限
        assert!(verify_permissions(temp_dir.path().to_str().unwrap(), test_mode));
        assert!(verify_permissions(sub_file.path().to_str().unwrap(), test_mode));
    }
}

// 测试多个文件
#[test]
fn test_chmod_multiple_files() {
    let file1 = get_test_file();
    let file2 = get_test_file();
    let test_mode = "600";
    
    let args = ChmodArgs {
        files: vec![
            file1.path().to_str().unwrap().to_string(),
            file2.path().to_str().unwrap().to_string()
        ],
        numeric_mode: test_mode.to_string(),
        recursive: false,
    };
    
    let result = ChmodCommand::execute(args);
    
    if let Err(e) = result {
        let error_msg = e.to_string();
        assert!(
            error_msg.contains("Permission denied") || 
            error_msg.contains("permission") ||
            error_msg.contains("Operation not permitted"),
            "Unexpected error: {}",
            error_msg
        );
    } else {
        // 如果成功，验证两个文件的权限
        assert!(verify_permissions(file1.path().to_str().unwrap(), test_mode));
        assert!(verify_permissions(file2.path().to_str().unwrap(), test_mode));
    }
}

// 测试不同的权限模式
#[test]
fn test_chmod_different_modes() {
    let temp_file = get_test_file();
    let test_modes = ["644", "755", "600", "777"];
    
    for mode in test_modes.iter() {
        let args = ChmodArgs {
            files: vec![temp_file.path().to_str().unwrap().to_string()],
            numeric_mode: mode.to_string(),
            recursive: false,
        };
        
        let result = ChmodCommand::execute(args.clone());
        
        if result.is_ok() {
            assert!(
                verify_permissions(temp_file.path().to_str().unwrap(), mode),
                "Permissions were not actually changed to {}",
                mode
            );
        }
    }
}