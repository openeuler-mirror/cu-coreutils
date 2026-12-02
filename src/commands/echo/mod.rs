mod args;
pub use args::EchoArgs;
use utilslib::command::Command;
use std::error::Error;

pub struct EchoCommand;

impl Command for EchoCommand {
    type Args = EchoArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        // 处理转义字符 - 遵循GNU coreutils标准行为
        // 如果显式指定了-e，则启用转义；如果显式指定了-E或都未指定，则禁用转义
        let processed_text = if args.escapes && !args.no_escapes {
            process_escapes(&args.text.join(" "))
        } else {
            // 默认行为：不解释转义序列，直接输出
            args.text.join(" ")
        };

        // 输出文本
        print!("{}", processed_text);
        
        // 处理换行符
        if !args.no_newline {
            println!();
        }
        
        Ok(())
    }
}

/// 处理转义字符
fn process_escapes(input: &str) -> String {
    let mut result = String::new();
    let mut chars = input.chars().peekable();
    
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(&next_char) = chars.peek() {
                match next_char {
                    '\\' => { result.push('\\'); chars.next(); }
                    'a' => { result.push('\x07'); chars.next(); }
                    'b' => { result.push('\x08'); chars.next(); }
                    'c' => { return result; }
                    'e' => { result.push('\x1B'); chars.next(); }
                    'f' => { result.push('\x0C'); chars.next(); }
                    'n' => { result.push('\n'); chars.next(); }
                    'r' => { result.push('\r'); chars.next(); }
                    't' => { result.push('\t'); chars.next(); }
                    'v' => { result.push('\x0B'); chars.next(); }
                    '0'..='7' => {
                        // 处理八进制转义序列
                        chars.next(); // 消耗当前的数字字符
                        let mut octal_str = String::new();
                        octal_str.push(next_char);
                        
                        // 最多再读取2个八进制数字
                        for _ in 0..2 {
                            if let Some(&c) = chars.peek() {
                                if ('0'..='7').contains(&c) {
                                    octal_str.push(c);
                                    chars.next();
                                } else {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                        
                        // 将八进制字符串转换为字符
                        if let Ok(octal_val) = u8::from_str_radix(&octal_str, 8) {
                            result.push(octal_val as char);
                        }
                    }
                    _ => {
                        // 对于不认识的转义序列，保持原样
                        result.push('\\');
                        chars.next(); // 消耗下一个字符
                        result.push(next_char);
                    }
                }
            } else {
                result.push(c);
            }
        } else {
            result.push(c);
        }
    }
    
    result
}

#[cfg(test)]
mod test;