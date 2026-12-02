// src/commands/echo/test.rs
use std::process::Command;

// 辅助函数：运行 echo 命令并捕获输出
fn run_echo_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    // 运行命令并捕获输出
    let output = Command::new("target/debug/cu-coreutils")
        .arg("echo")
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    
    // 读取输出内容
    let result = String::from_utf8(output.stdout)?;
    Ok(result)
}

// 测试基本输出
#[test]
fn test_echo_basic() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_echo_command(&["Hello World"])?;
    assert_eq!(output, "Hello World\n");
    
    let output = run_echo_command(&["Multiple", "words", "test"])?;
    assert_eq!(output, "Multiple words test\n");
    
    Ok(())
}

// 测试不换行选项
#[test]
fn test_echo_no_newline() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_echo_command(&["-n", "Hello World"])?;
    assert_eq!(output, "Hello World");
    
    let output = run_echo_command(&["-n", "No", "newline"])?;
    assert_eq!(output, "No newline");
    
    Ok(())
}

// 测试转义字符处理
#[test]
fn test_echo_escapes() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_echo_command(&["-e", "Hello\\nWorld"])?;
    assert_eq!(output, "Hello\nWorld\n");
    
    let output = run_echo_command(&["-e", "Tab\\tseparated"])?;
    assert_eq!(output, "Tab\tseparated\n");
    
    let output = run_echo_command(&["-e", "Backslash\\\\test"])?;
    assert_eq!(output, "Backslash\\test\n");
    
    Ok(())
}

// 测试禁用转义字符（默认行为）
#[test]
fn test_echo_no_escapes() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_echo_command(&["Hello\\nWorld"])?;
    assert_eq!(output, "Hello\\nWorld\n");
    
    let output = run_echo_command(&["-E", "Hello\\nWorld"])?;
    assert_eq!(output, "Hello\\nWorld\n");
    
    Ok(())
}

// 测试特殊转义字符
#[test]
fn test_echo_special_escapes() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_echo_command(&["-e", "Bell\\a"])?;
    assert_eq!(output, "Bell\x07\n");
    
    let output = run_echo_command(&["-e", "Backspace\\b"])?;
    assert_eq!(output, "Backspace\x08\n");
    
    let output = run_echo_command(&["-e", "Escape\\e"])?;
    assert_eq!(output, "Escape\x1B\n");
    
    let output = run_echo_command(&["-e", "Form\\ffeed"])?;
    assert_eq!(output, "Form\x0Cfeed\n");
    
    let output = run_echo_command(&["-e", "Return\\r"])?;
    assert_eq!(output, "Return\r\n");
    
    let output = run_echo_command(&["-e", "Vertical\\vtab"])?;
    assert_eq!(output, "Vertical\x0Btab\n");
    
    Ok(())
}


// 测试以连字符开头的文本
#[test]
fn test_echo_hyphen_text() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_echo_command(&["--", "-n", "test"])?;
    assert_eq!(output, "-n test\n");
    
    let output = run_echo_command(&["--", "-e", "text"])?;
    assert_eq!(output, "-e text\n");
    
    let output = run_echo_command(&["-n", "--", "-e", "test"])?;
    assert_eq!(output, "-e test");
    
    Ok(())
}

// 测试空输入
#[test]
fn test_echo_empty() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_echo_command(&[""])?;
    assert_eq!(output, "\n");
    
    let output = run_echo_command(&["-n", ""])?;
    assert_eq!(output, "");
    
    Ok(())
}

// 测试多个空格处理
#[test]
fn test_echo_multiple_spaces() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_echo_command(&["Multiple  spaces   here"])?;
    assert_eq!(output, "Multiple  spaces   here\n");
    
    let output = run_echo_command(&["-e", "Tab\\t\\t\\ttest"])?;
    assert_eq!(output, "Tab\t\t\ttest\n");
    
    Ok(())
}

// 测试混合选项和文本
#[test]
fn test_echo_mixed_options() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_echo_command(&["-e", "-n", "Hello\\nWorld"])?;
    assert_eq!(output, "Hello\nWorld");
    
    let output = run_echo_command(&["-n", "-e", "Test\\ttext"])?;
    assert_eq!(output, "Test\ttext");
    
    Ok(())
}

// 测试转义字符在文本中间
#[test]
fn test_echo_escapes_in_middle() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_echo_command(&["-e", "Start\\nMiddle\\nEnd"])?;
    assert_eq!(output, "Start\nMiddle\nEnd\n");
    
    let output = run_echo_command(&["-e", "Before\\tafter"])?;
    assert_eq!(output, "Before\tafter\n");
    
    Ok(())
}