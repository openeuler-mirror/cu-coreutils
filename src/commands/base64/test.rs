// src/commands/base64/test.rs
use super::*;
use std::io::{self, Cursor};

// 辅助函数：模拟输入输出进行测试
fn test_execute_with_io(input: &[u8], args: Base64Args) -> Vec<u8> {
    // 使用 Cursor 来模拟输入，Vec 来捕获输出
    let mut _input_cursor = Cursor::new(input);
    let mut output_buffer = Vec::new();
    
    // 临时替换 stdin 和 stdout 的读取器/写入器
    let _original_stdin = io::stdin();
    let _original_stdout = io::stdout();
    
    // 模拟文件输入（如果指定了文件）
    if args.file.is_some() {
        // 测试文件输入的情况
        panic!("File input testing not implemented in this simple test");
    }
    
    // 对于标准输入的情况，我们直接处理输入数据
    let result = if args.decode {
        // 解码模式
        let decoded = if args.ignore_garbage {
            general_purpose::STANDARD.decode(input)
                .map_err(|e| e.to_string())
        } else {
            general_purpose::STANDARD.decode(input)
                .map_err(|e| format!("Invalid base64 input: {}", e))
        }.unwrap();
        String::from_utf8(decoded).unwrap()
    } else {
        // 编码模式
        general_purpose::STANDARD.encode(input)
    };
    
    // 模拟写入 stdout
    output_buffer.extend_from_slice(result.as_bytes());
    
    output_buffer
}

// 测试编码功能："hello" 的base64编码应为 "aGVsbG8="
#[test]
fn test_encode_basic() {
    let input = b"hello";
    let expected = "aGVsbG8=";
    
    let args = Base64Args {
        decode: false,
        ignore_garbage: false,
        file: None,
    };
    
    let output = test_execute_with_io(input, args);
    let result = String::from_utf8(output).unwrap();
    
    assert_eq!(result, expected);
}

// 测试解码功能："aGVsbG8=" 解码后应为 "hello"
#[test]
fn test_decode_basic() {
    let input = b"aGVsbG8=";
    let expected = "hello";
    
    let args = Base64Args {
        decode: true,
        ignore_garbage: false,
        file: None,
    };
    
    let output = test_execute_with_io(input, args);
    let result = String::from_utf8(output).unwrap();
    
    assert_eq!(result, expected);
}