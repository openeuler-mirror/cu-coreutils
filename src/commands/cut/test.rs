// src/commands/cut/test.rs
use super::*;
use std::io::Write;
use tempfile::NamedTempFile;
use std::io::{self};

// 创建一个包装函数来捕获输出
fn run_cut_with_output(args: CutArgs) -> Result<String, Box<dyn Error>> {
    let mut output = Vec::new();
    
    // 对于文件测试，我们可以直接读取文件内容并处理
    if !args.files.is_empty() && args.files[0] != "-" {
        // 创建一个模拟的输入读取器
        let content = std::fs::read_to_string(&args.files[0])?;
        let input = io::Cursor::new(content);
        
        // 处理输入并写入到输出缓冲区
        let delimiter = if args.delimiter.len() == 1 {
            args.delimiter.chars().next().unwrap()
        } else {
            return Err("Invalid delimiter".into());
        };
        
        process_input_test(input, &args, delimiter, &mut output)?;
    }
    
    Ok(String::from_utf8(output)?)
}

// 修改后的 process_input 版本，直接接受输出写入器
fn process_input_test<R: io::BufRead>(
    mut input: R,
    args: &CutArgs,
    delimiter: char,
    output: &mut Vec<u8>,
) -> Result<(), Box<dyn Error>> {
    let line_terminator = if args.zero_terminated { b'\0' } else { b'\n' };
    
    let mut line = Vec::new();
    loop {
        line.clear();
        let bytes_read = input.read_until(line_terminator, &mut line)?;
        if bytes_read == 0 {
            break;
        }
        
        let terminator_len = if line.ends_with(&[line_terminator]) { 1 } else { 0 };
        let line_len = line.len() - terminator_len;
        let line_str = match std::str::from_utf8(&line[..line_len]) {
            Ok(s) => s,
            Err(_) => {
                if args.bytes.is_some() {
                    process_byte_line(&line[..line_len], args, output)?;
                    if terminator_len > 0 {
                        output.write_all(&[line_terminator])?;
                    }
                    continue;
                }
                return Err("cut: invalid UTF-8 data".into());
            }
        };
        
        if args.fields.is_some() {
            process_fields_line(line_str, args, delimiter, output)?;
        } else if args.chars.is_some() {
            process_chars_line(line_str, args, output)?;
        } else if args.bytes.is_some() {
            process_bytes_line(line_str, args, output)?;
        }
        
        if terminator_len > 0 {
            output.write_all(&[line_terminator])?;
        }
    }
    
    Ok(())
}

// 测试基本字段切割功能
#[test]
fn test_cut_fields_basic() -> Result<(), Box<dyn Error>> {
    let mut file = NamedTempFile::new()?;
    writeln!(file, "apple:banana:cherry")?;
    writeln!(file, "date:fig:grape")?;
    
    let args = CutArgs {
        files: vec![file.path().to_string_lossy().to_string()],
        delimiter: ":".to_string(),
        fields: Some("1,3".to_string()),
        bytes: None,
        chars: None,
        only_delimited: false,
        complement: false,
        zero_terminated: false,
    };
    
    let output = run_cut_with_output(args)?;
    let lines: Vec<&str> = output.trim().split('\n').collect();
    
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "apple:cherry");
    assert_eq!(lines[1], "date:grape");
    
    Ok(())
}

// 测试单个字段选择
#[test]
fn test_cut_single_field() -> Result<(), Box<dyn Error>> {
    let mut file = NamedTempFile::new()?;
    writeln!(file, "a,b,c,d,e")?;
    writeln!(file, "1,2,3,4,5")?;
    
    let args = CutArgs {
        files: vec![file.path().to_string_lossy().to_string()],
        delimiter: ",".to_string(),
        fields: Some("3".to_string()),
        bytes: None,
        chars: None,
        only_delimited: false,
        complement: false,
        zero_terminated: false,
    };
    
    let output = run_cut_with_output(args)?;
    let lines: Vec<&str> = output.trim().split('\n').collect();
    
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "c");
    assert_eq!(lines[1], "3");
    
    Ok(())
}

// 测试范围字段选择
#[test]
fn test_cut_field_range() -> Result<(), Box<dyn Error>> {
    let mut file = NamedTempFile::new()?;
    writeln!(file, "1-2-3-4-5")?;
    writeln!(file, "a-b-c-d-e")?;
    
    let args = CutArgs {
        files: vec![file.path().to_string_lossy().to_string()],
        delimiter: "-".to_string(),
        fields: Some("2-4".to_string()),
        bytes: None,
        chars: None,
        only_delimited: false,
        complement: false,
        zero_terminated: false,
    };
    
    let output = run_cut_with_output(args)?;
    let lines: Vec<&str> = output.trim().split('\n').collect();
    
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "2-3-4");
    assert_eq!(lines[1], "b-c-d");
    
    Ok(())
}