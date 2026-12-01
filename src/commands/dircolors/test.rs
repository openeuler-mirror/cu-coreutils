// src/commands/dircolors/test.rs
use std::process::Command;
use tempfile::NamedTempFile;
use std::io::Write;

// 辅助函数：运行 dircolors 命令并捕获输出
fn run_dircolors_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    // 运行命令并捕获输出
    let output = Command::new("target/debug/cu-coreutils")
        .arg("dircolors")
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    // 读取输出内容
    let result = String::from_utf8(output.stdout)?;
    Ok(result)
}

// 测试打印默认数据库
#[test]
fn test_dircolors_print_database() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_dircolors_command(&["-p"])?;
    
    // 验证输出包含默认配置内容
    assert!(output.contains("# Default color setup for dircolors"));
    assert!(output.contains("DIR 01;34"));
    assert!(output.contains("LINK 01;36"));
    assert!(output.contains("EXEC 01;32"));
    assert!(output.contains("*.tar 31"));
    
    Ok(())
}

// 测试Bourne shell输出格式
#[test]
fn test_dircolors_bourne_shell() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_dircolors_command(&["-b"])?;
    
    // 验证Bourne shell格式
    assert!(output.contains("LS_COLORS="));
    assert!(output.contains("export LS_COLORS"));
    assert!(output.contains("DIR=01;34"));
    assert!(output.contains("LINK=01;36"));
    
    Ok(())
}

// 测试默认输出格式
#[test]
fn test_dircolors_default_output() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_dircolors_command(&[])?;
    
    // 验证默认输出格式
    assert!(output.contains("export LS_COLORS="));
    assert!(output.contains("DIR=01;34"));
    assert!(output.contains("LINK=01;36"));
    
    Ok(())
}

// 测试使用自定义配置文件
#[test]
fn test_dircolors_custom_config() -> Result<(), Box<dyn std::error::Error>> {
    // 创建临时配置文件
    let mut config_file = NamedTempFile::new()?;
    writeln!(config_file, "# Custom config")?;
    writeln!(config_file, "DIR 01;35")?;
    writeln!(config_file, "LINK 01;37")?;
    writeln!(config_file, "*.txt 32")?;
    
    let config_path = config_file.path().to_string_lossy();
    let output = run_dircolors_command(&[&config_path])?;
    
    // 验证使用自定义配置
    assert!(output.contains("DIR=01;35"));
    assert!(output.contains("LINK=01;37"));
    assert!(output.contains("*.txt=32"));
    
    Ok(())
}

// 测试同时使用配置文件和Bourne shell选项
#[test]
fn test_dircolors_config_with_bourne_shell() -> Result<(), Box<dyn std::error::Error>> {
    // 创建临时配置文件
    let mut config_file = NamedTempFile::new()?;
    writeln!(config_file, "DIR 01;35")?;
    writeln!(config_file, "LINK 01;37")?;
    
    let config_path = config_file.path().to_string_lossy();
    let output = run_dircolors_command(&["-b", &config_path])?;
    
    // 验证Bourne shell格式和自定义配置
    assert!(output.contains("LS_COLORS="));
    assert!(output.contains("export LS_COLORS"));
    assert!(output.contains("DIR=01;35"));
    assert!(output.contains("LINK=01;37"));
    
    Ok(())
}

// 测试空配置文件
#[test]
fn test_dircolors_empty_config() -> Result<(), Box<dyn std::error::Error>> {
    // 创建空配置文件
    let config_file = NamedTempFile::new()?;
    let config_path = config_file.path().to_string_lossy();
    
    let output = run_dircolors_command(&[&config_path])?;
    
    // 空配置文件应该产生空的LS_COLORS
    assert!(output.contains("export LS_COLORS=''") || output.contains("LS_COLORS=''"));
    
    Ok(())
}

// 测试无效配置文件内容
#[test]
fn test_dircolors_invalid_config() -> Result<(), Box<dyn std::error::Error>> {
    // 创建包含无效内容的配置文件
    let mut config_file = NamedTempFile::new()?;
    writeln!(config_file, "INVALID_LINE_WITHOUT_SPACE")?;
    writeln!(config_file, "DIR 01;34")?;
    writeln!(config_file, "ANOTHER_INVALID_LINE")?;
    
    let config_path = config_file.path().to_string_lossy();
    let output = run_dircolors_command(&[&config_path])?;
    
    // 应该只解析有效的行
    assert!(output.contains("DIR=01;34"));
    // 无效行应该被忽略
    
    Ok(())
}