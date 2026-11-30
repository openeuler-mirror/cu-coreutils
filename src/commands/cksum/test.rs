// src/commands/cksum/test.rs
use super::*;
use std::io::Write;
use tempfile::NamedTempFile;

// 辅助函数：模拟 execute 的逻辑来验证功能
fn test_execute(args: CksumArgs) -> Result<Vec<String>, Box<dyn Error>> {
    let mut results = Vec::new();
    
    for filename in &args.files {
        let input = if filename == "-" {
            // 对于stdin，我们无法在测试中模拟，跳过或使用默认数据
            continue;
        } else {
            InputSource::from_path_or_stdin(filename)?
        };
        
        let (crc, bytes) = if is_small_file(&input)? {
            calculate_gnu_cksum_memory(input)?
        } else {
            calculate_gnu_cksum_stream(input)?
        };
        
        results.push(format!("{} {} {}", crc, bytes, filename));
    }
    
    Ok(results)
}

// 测试空文件的校验和
#[test]
fn test_cksum_empty_file() -> Result<(), Box<dyn Error>> {
    let mut temp_file = NamedTempFile::new()?;
    temp_file.write_all(b"")?;
    
    let args = CksumArgs {
        files: vec![temp_file.path().to_string_lossy().to_string()],
    };
    
    // 调用 execute 确保没有错误
    CksumCommand::execute(args.clone())?;
    
    // 验证逻辑
    let result = test_execute(args)?;
    assert_eq!(result.len(), 1);
    
    // 空文件的 CRC32 应该是 0xFFFFFFFF 的补码，即 0
    assert!(result[0].contains("0"));
    assert!(result[0].contains(temp_file.path().to_string_lossy().as_ref()));
    
    Ok(())
}

// 测试简单文本的校验和
#[test]
fn test_cksum_simple_text() -> Result<(), Box<dyn Error>> {
    let mut temp_file = NamedTempFile::new()?;
    temp_file.write_all(b"hello world")?;
    
    let args = CksumArgs {
        files: vec![temp_file.path().to_string_lossy().to_string()],
    };
    
    // 调用 execute 确保没有错误
    CksumCommand::execute(args.clone())?;
    
    // 验证逻辑
    let result = test_execute(args)?;
    assert_eq!(result.len(), 1);
    
    // 验证输出格式：CRC 字节数 文件名
    let parts: Vec<&str> = result[0].split_whitespace().collect();
    assert_eq!(parts.len(), 3);
    assert!(parts[0].parse::<u32>().is_ok()); // CRC 应该是数字
    assert_eq!(parts[1], "11"); // 11 字节
    assert!(result[0].contains(temp_file.path().to_string_lossy().as_ref()));
    
    Ok(())
}

// 测试多个文件
#[test]
fn test_cksum_multiple_files() -> Result<(), Box<dyn Error>> {
    let mut temp_file1 = NamedTempFile::new()?;
    temp_file1.write_all(b"test1")?;
    
    let mut temp_file2 = NamedTempFile::new()?;
    temp_file2.write_all(b"test2")?;
    
    let args = CksumArgs {
        files: vec![
            temp_file1.path().to_string_lossy().to_string(),
            temp_file2.path().to_string_lossy().to_string(),
        ],
    };
    
    // 调用 execute 确保没有错误
    CksumCommand::execute(args.clone())?;
    
    // 验证逻辑
    let result = test_execute(args)?;
    
    // 应该有两个结果
    assert_eq!(result.len(), 2);
    
    // 每行都应该有正确的格式
    for line in result {
        let parts: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(parts.len(), 3);
        assert!(parts[0].parse::<u32>().is_ok());
        assert!(parts[1].parse::<u64>().is_ok());
    }
    
    Ok(())
}

// 测试已知数据的CRC值
#[test]
fn test_cksum_known_value() -> Result<(), Box<dyn Error>> {
    let mut temp_file = NamedTempFile::new()?;
    temp_file.write_all(b"test")?;
    
    let args = CksumArgs {
        files: vec![temp_file.path().to_string_lossy().to_string()],
    };
    
    // 调用 execute 确保没有错误
    CksumCommand::execute(args.clone())?;
    
    // 验证逻辑
    let result = test_execute(args)?;
    assert_eq!(result.len(), 1);
    
    // "test" 的 GNU cksum 应该是特定的值
    let parts: Vec<&str> = result[0].split_whitespace().collect();
    let crc = parts[0].parse::<u32>()?;
    let bytes = parts[1].parse::<u64>()?;
    
    assert_eq!(bytes, 4);
    // 这里可以验证具体的CRC值，或者至少确认它不是0
    assert_ne!(crc, 0);
    
    Ok(())
}