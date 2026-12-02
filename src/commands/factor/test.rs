// src/commands/factor/test.rs
use std::process::Command;

// 辅助函数：运行 factor 命令并捕获输出
fn run_factor_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("factor")
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    let result = String::from_utf8(output.stdout)?;
    Ok(result)
}

// 测试基本质数和合数分解
#[test]
fn test_factor_basic_numbers() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_factor_command(&["2"])?;
    assert_eq!(output, "2: 2\n");
    
    let output = run_factor_command(&["4"])?;
    assert_eq!(output, "4: 2 2\n");
    
    let output = run_factor_command(&["15"])?;
    assert_eq!(output, "15: 3 5\n");
    
    Ok(())
}

// 测试多个数字输入
#[test]
fn test_factor_multiple_inputs() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_factor_command(&["6", "12", "18"])?;
    assert_eq!(output, "6: 2 3\n12: 2 2 3\n18: 2 3 3\n");
    
    Ok(())
}

// 测试包含1的情况
#[test]
fn test_factor_with_one() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_factor_command(&["1"])?;
    assert_eq!(output, "1: 1\n");
    
    Ok(())
}
