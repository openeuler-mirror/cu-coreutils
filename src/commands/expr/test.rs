// src/commands/expr/test.rs
use std::process::Command;

// 辅助函数：运行 expr 命令并捕获输出
fn run_expr_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    // 运行命令并捕获输出
    let output = Command::new("target/debug/cu-coreutils")
        .arg("expr")
        .args(args)
        .output()?;
    
    // 读取输出内容
    let result = String::from_utf8(output.stdout)?;
    Ok(result)
}

// 测试基本算术运算
#[test]
fn test_expr_arithmetic() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_expr_command(&["2", "+", "3"])?;
    assert_eq!(output.trim(), "5");
    
    let output = run_expr_command(&["10", "-", "4"])?;
    assert_eq!(output.trim(), "6");
    
    let output = run_expr_command(&["3", "*", "4"])?;
    assert_eq!(output.trim(), "12");
    
    let output = run_expr_command(&["15", "/", "3"])?;
    assert_eq!(output.trim(), "5");
    
    Ok(())
}

// 测试比较运算
#[test]
fn test_expr_comparison() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_expr_command(&["5", ">", "3"])?;
    assert_eq!(output.trim(), "1");
    
    let output = run_expr_command(&["3", "=", "3"])?;
    assert_eq!(output.trim(), "1");
    
    let output = run_expr_command(&["2", "!=", "3"])?;
    assert_eq!(output.trim(), "1");
    
    let output = run_expr_command(&["hello", "=", "world"])?;
    assert_eq!(output.trim(), "0");
    
    Ok(())
}

// 测试逻辑运算
#[test]
fn test_expr_logical() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_expr_command(&["1", "&", "1"])?;
    assert_eq!(output.trim(), "1");
    
    let output = run_expr_command(&["0", "&", "1"])?;
    assert_eq!(output.trim(), "0");
    
    let output = run_expr_command(&["0", "|", "1"])?;
    assert_eq!(output.trim(), "1");
    
    let output = run_expr_command(&["0", "|", "0"])?;
    assert_eq!(output.trim(), "0");
    
    Ok(())
}

// 测试复杂表达式
#[test]
fn test_expr_complex() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_expr_command(&["2", "+", "3", "*", "4"])?;
    assert_eq!(output.trim(), "14"); // 2 + (3 * 4) = 14
    
    let output = run_expr_command(&["10", "-", "2", "*", "3"])?;
    assert_eq!(output.trim(), "4"); // 10 - (2 * 3) = 4
    
    Ok(())
}

// 测试错误情况
#[test]
fn test_expr_errors() -> Result<(), Box<dyn std::error::Error>> {
    // 除零错误
    let output = Command::new("target/debug/cu-coreutils")
        .arg("expr")
        .args(&["10", "/", "0"])
        .output()?;
    assert!(!output.status.success());
    
    // 缺少操作数
    let output = Command::new("target/debug/cu-coreutils")
        .arg("expr")
        .args(&["2", "+"])
        .output()?;
    assert!(!output.status.success());
    
    Ok(())
}

// 测试退出码
#[test]
fn test_expr_exit_codes() -> Result<(), Box<dyn std::error::Error>> {
    // 真值应该返回0
    let output = Command::new("target/debug/cu-coreutils")
        .arg("expr")
        .args(&["1", "=", "1"])
        .output()?;
    assert!(output.status.success());
    
    // 假值应该返回1
    let output = Command::new("target/debug/cu-coreutils")
        .arg("expr")
        .args(&["1", "=", "0"])
        .output()?;
    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(1));
    
    // 错误应该返回2
    let output = Command::new("target/debug/cu-coreutils")
        .arg("expr")
        .args(&["2", "+"])
        .output()?;
    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(2));
    
    Ok(())
}