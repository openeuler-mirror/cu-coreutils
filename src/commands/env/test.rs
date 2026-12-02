// src/commands/env/test.rs
use std::process::Command;
use std::env;

// 辅助函数：运行 env 命令并捕获输出
fn run_env_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    // 运行命令并捕获输出
    let output = Command::new("target/debug/cu-coreutils")
        .arg("env")
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    // 读取输出内容
    let result = String::from_utf8(output.stdout)?;
    Ok(result)
}

// 测试基本环境变量显示
#[test]
fn test_env_basic() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_env_command(&[])?;
    
    // 应该包含一些常见的环境变量
    assert!(output.contains("PATH=") || output.contains("HOME=") || output.contains("USER="));
    assert!(output.contains('=')); // 应该包含等号分隔符
    
    Ok(())
}

// 测试清空环境
#[test]
fn test_env_ignore_environment() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_env_command(&["-i"])?;
    
    // 清空环境后应该只有很少或没有环境变量
    let lines: Vec<&str> = output.trim().split('\n').collect();
    assert!(lines.len() <= 1); // 可能只有空行或完全空
    
    Ok(())
}

// 测试取消设置环境变量
#[test]
fn test_env_unset_variables() -> Result<(), Box<dyn std::error::Error>> {
    // 先设置一个测试环境变量
    env::set_var("TEST_ENV_VAR", "test_value");
    
    let output = run_env_command(&["-u", "TEST_ENV_VAR"])?;
    
    // 测试变量应该不存在于输出中
    assert!(!output.contains("TEST_ENV_VAR="));
    
    Ok(())
}

// 测试取消设置多个环境变量
#[test]
fn test_env_unset_multiple() -> Result<(), Box<dyn std::error::Error>> {
    // 设置测试环境变量
    env::set_var("TEST_VAR1", "value1");
    env::set_var("TEST_VAR2", "value2");
    env::set_var("TEST_VAR3", "value3");
    
    let output = run_env_command(&["-u", "TEST_VAR1", "-u", "TEST_VAR2"])?;
    
    // 取消设置的变量应该不存在
    assert!(!output.contains("TEST_VAR1="));
    assert!(!output.contains("TEST_VAR2="));
    // 未取消设置的变量应该还在
    assert!(output.contains("TEST_VAR3="));
    
    Ok(())
}

// 测试同时使用清空和取消设置
#[test]
fn test_env_ignore_and_unset() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_env_command(&["-i", "-u", "NONEXISTENT"])?;
    
    // 清空环境后应该没有变量
    let lines: Vec<&str> = output.trim().split('\n').collect();
    assert!(lines.len() <= 1);
    
    Ok(())
}

// 测试执行命令
#[test]
fn test_env_execute_command() -> Result<(), Box<dyn std::error::Error>> {
    // 测试执行 echo 命令
    let output = run_env_command(&["echo", "hello", "world"])?;
    assert_eq!(output.trim(), "hello world");
    
    // 测试执行 pwd 命令
    let output = run_env_command(&["pwd"])?;
    assert!(!output.trim().is_empty());
    
    Ok(())
}

// 测试带环境修改的命令执行
#[test]
fn test_env_execute_with_modified_env() -> Result<(), Box<dyn std::error::Error>> {
    // 测试在清空环境下执行命令
    let output = run_env_command(&["-i", "echo", "test"])?;
    assert_eq!(output.trim(), "test");
    
    Ok(())
}


// 测试混合使用所有选项
#[test]
fn test_env_all_options() -> Result<(), Box<dyn std::error::Error>> {
    // 设置一些测试变量
    env::set_var("TEST_VAR_A", "value_a");
    env::set_var("TEST_VAR_B", "value_b");
    
    let output = run_env_command(&["-i", "-u", "TEST_VAR_A", "-u", "TEST_VAR_B", "echo", "mixed_test"])?;
    
    // 应该执行成功并输出命令结果
    assert_eq!(output.trim(), "mixed_test");
    
    Ok(())
}
