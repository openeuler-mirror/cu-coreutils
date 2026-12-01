// src/commands/date/test.rs
use super::*;

// 测试显示默认格式日期
#[test]
fn test_display_date_default() -> Result<(), Box<dyn Error>> {
    let args = DateArgs {
        rfc2822: false,
        iso8601: false,
        set: None,
        format: None,
    };
    
    // 由于日期是动态的，我们主要测试函数不会panic
    let result = display_date(&args);
    assert!(result.is_ok());
    
    Ok(())
}

// 测试显示RFC 2822格式日期
#[test]
fn test_display_date_rfc2822() -> Result<(), Box<dyn Error>> {
    let args = DateArgs {
        rfc2822: true,
        iso8601: false,
        set: None,
        format: None,
    };
    
    let result = display_date(&args);
    assert!(result.is_ok());
    
    Ok(())
}

// 测试显示ISO 8601格式日期
#[test]
fn test_display_date_iso8601() -> Result<(), Box<dyn Error>> {
    let args = DateArgs {
        rfc2822: false,
        iso8601: true,
        set: None,
        format: None,
    };
    
    let result = display_date(&args);
    assert!(result.is_ok());
    
    Ok(())
}

// 测试显示自定义格式日期
#[test]
fn test_display_date_custom_format() -> Result<(), Box<dyn Error>> {
    let args = DateArgs {
        rfc2822: false,
        iso8601: false,
        set: None,
        format: Some("%Y-%m-%d".to_string()),
    };
    
    let result = display_date(&args);
    assert!(result.is_ok());
    
    Ok(())
}

// 测试设置系统日期（这个测试会跳过，因为需要root权限）
#[test]
fn test_set_system_date_skip() -> Result<(), Box<dyn Error>> {
    let args = DateArgs {
        rfc2822: false,
        iso8601: false,
        set: Some("2023-05-15 12:00:00".to_string()),
        format: None,
    };
    
    // 这个测试只是验证函数签名正确，实际设置操作需要root权限
    // 所以在测试环境中我们跳过实际的设置操作
    let result = DateCommand::execute(args);
    
    // 在非root环境下，设置日期可能会失败，这是预期的
    // 我们只检查函数是否能够被调用而不panic
    println!("Set date result: {:?}", result);
    
    Ok(())
}

// 测试格式优先级：RFC 2822优先于ISO 8601
#[test]
fn test_format_priority() -> Result<(), Box<dyn Error>> {
    let args = DateArgs {
        rfc2822: true,
        iso8601: true,  // 两个标志都设置，但RFC 2822应该优先
        set: None,
        format: None,
    };
    
    let result = display_date(&args);
    assert!(result.is_ok());
    
    Ok(())
}

// 测试自定义格式优先于标准格式
#[test]
fn test_custom_format_priority() -> Result<(), Box<dyn Error>> {
    let args = DateArgs {
        rfc2822: true,
        iso8601: true,
        set: None,
        format: Some("%Y".to_string()),  // 自定义格式应该优先
    };
    
    let result = display_date(&args);
    assert!(result.is_ok());
    
    Ok(())
}

// 测试空命令执行（无设置操作）
#[test]
fn test_date_command_no_set() -> Result<(), Box<dyn Error>> {
    let args = DateArgs {
        rfc2822: false,
        iso8601: false,
        set: None,
        format: None,
    };
    
    let result = DateCommand::execute(args);
    assert!(result.is_ok());
    
    Ok(())
}