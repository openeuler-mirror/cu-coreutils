// src/commands/chown/test.rs
use super::*;
use tempfile::NamedTempFile;

// 辅助函数：获取当前用户有权限修改的测试用户和组
fn get_test_owner_and_group() -> (String, String) {
    // 使用当前用户和组
    let current_user = whoami::username();
    let current_group = current_user.clone();
    (current_user, current_group)
}

// 辅助函数：验证文件的所有者和组
fn verify_ownership(path: &str, expected_owner: Option<&str>, expected_group: Option<&str>) -> bool {
    let output = std::process::Command::new("ls")
        .arg("-l")
        .arg(path)
        .output()
        .unwrap();
    
    let output_str = String::from_utf8(output.stdout).unwrap();
    let parts: Vec<&str> = output_str.split_whitespace().collect();
    
    if parts.len() < 4 {
        return false;
    }
    
    let mut owner_ok = true;
    let mut group_ok = true;
    
    if let Some(expected_owner) = expected_owner {
        owner_ok = parts[2] == expected_owner;
    }
    
    if let Some(expected_group) = expected_group {
        group_ok = parts[3] == expected_group;
    }
    
    owner_ok && group_ok
}

// 测试基本 chown 功能 - 只修改所有者
#[test]
fn test_chown_owner_only() {
    let temp_file = NamedTempFile::new().unwrap();
    let (test_owner, _) = get_test_owner_and_group();
    
    let args = ChownArgs {
        recursive: false,
        reference: None,
        silent: false,
        verbose: false,
        owner_group: test_owner.clone(),
        files: vec![temp_file.path().to_str().unwrap().to_string()],
    };
    
    // 执行 chown 命令
    let result = ChownCommand::execute(args);
    
    // 检查执行结果
    if result.is_ok() {
        assert!(
            verify_ownership(temp_file.path().to_str().unwrap(), Some(&test_owner), None),
            "Owner was not actually changed to {}",
            test_owner
        );
    } else {
        // 如果失败，检查是否是权限错误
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

// 测试基本 chown 功能 - 修改所有者和组
#[test]
fn test_chown_owner_and_group() {
    let temp_file = NamedTempFile::new().unwrap();
    let (test_owner, test_group) = get_test_owner_and_group();
    
    let args = ChownArgs {
        recursive: false,
        reference: None,
        silent: false,
        verbose: false,
        owner_group: format!("{}:{}", test_owner, test_group),
        files: vec![temp_file.path().to_str().unwrap().to_string()],
    };
    
    // 执行 chown 命令
    let result = ChownCommand::execute(args);
    
    // 检查执行结果
    if result.is_ok() {
        assert!(
            verify_ownership(temp_file.path().to_str().unwrap(), Some(&test_owner), Some(&test_group)),
            "Owner and group were not actually changed to {}:{}",
            test_owner, test_group
        );
    } else {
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

// 测试只修改组 (:group 格式)
#[test]
fn test_chown_group_only() {
    let temp_file = NamedTempFile::new().unwrap();
    let (_, test_group) = get_test_owner_and_group();
    
    let args = ChownArgs {
        recursive: false,
        reference: None,
        silent: false,
        verbose: false,
        owner_group: format!(":{}", test_group),
        files: vec![temp_file.path().to_str().unwrap().to_string()],
    };
    
    // 执行 chown 命令
    let result = ChownCommand::execute(args);
    
    // 检查执行结果
    if result.is_ok() {
        assert!(
            verify_ownership(temp_file.path().to_str().unwrap(), None, Some(&test_group)),
            "Group was not actually changed to {}",
            test_group
        );
    } else {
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

// 测试无效的所有者/组格式
#[test]
fn test_chown_invalid_format() {
    let temp_file = NamedTempFile::new().unwrap();
    
    let args = ChownArgs {
        recursive: false,
        reference: None,
        silent: false,
        verbose: false,
        owner_group: "invalid:format:extra".to_string(), // 无效格式
        files: vec![temp_file.path().to_str().unwrap().to_string()],
    };
    
    // 应该失败，因为格式无效
    let result = ChownCommand::execute(args);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Invalid owner:group specification"));
}

// 测试静默模式
#[test]
fn test_chown_silent_mode() {
    let temp_file = NamedTempFile::new().unwrap();
    
    let args = ChownArgs {
        recursive: false,
        reference: None,
        silent: true,  // 静默模式
        verbose: false,
        owner_group: "nonexistent_user:invalid_group".to_string(),
        files: vec![temp_file.path().to_str().unwrap().to_string()],
    };
    
    // 静默模式下应该不会返回错误（即使参数无效）
    let result = ChownCommand::execute(args);
    assert!(result.is_ok());
}

// 测试无效路径
#[test]
fn test_chown_invalid_path() {
    let (test_owner, _) = get_test_owner_and_group();
    
    let args = ChownArgs {
        recursive: false,
        reference: None,
        silent: false,
        verbose: false,
        owner_group: test_owner,
        files: vec!["/invalid/path/that/does/not/exist".to_string()],
    };
    
    // 应该失败，因为路径不存在
    let result = ChownCommand::execute(args);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("No such file or directory"));
}

// 测试多个文件
#[test]
fn test_chown_multiple_files() {
    let file1 = NamedTempFile::new().unwrap();
    let file2 = NamedTempFile::new().unwrap();
    let (test_owner, test_group) = get_test_owner_and_group();
    
    let args = ChownArgs {
        recursive: false,
        reference: None,
        silent: false,
        verbose: false,
        owner_group: format!("{}:{}", test_owner, test_group),
        files: vec![
            file1.path().to_str().unwrap().to_string(),
            file2.path().to_str().unwrap().to_string()
        ],
    };
    
    let result = ChownCommand::execute(args);
    
    // 检查执行结果（可能因权限问题失败）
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

// 测试递归选项（基本验证参数处理）
#[test]
fn test_chown_recursive_option() {
    let temp_dir = tempfile::tempdir().unwrap();
    let (test_owner, test_group) = get_test_owner_and_group();
    
    let args = ChownArgs {
        recursive: true,  // 递归模式
        reference: None,
        silent: false,
        verbose: false,
        owner_group: format!("{}:{}", test_owner, test_group),
        files: vec![temp_dir.path().to_str().unwrap().to_string()],
    };
    
    let result = ChownCommand::execute(args);
    
    // 检查执行结果（可能因权限问题失败）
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