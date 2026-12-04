mod args;
pub use args::JoinArgs;

use utilslib::command::Command;
use utilslib::io::BufferedInput;
use std::error::Error;
use std::io::{self, BufRead, Write};
use std::collections::HashMap;

pub struct JoinCommand;

impl Command for JoinCommand {
    type Args = JoinArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        // 打开第一个文件
        let input1 = if args.file1 == "-" {
            BufferedInput::Stdin(io::BufReader::new(io::stdin()))
        } else {
            BufferedInput::File(io::BufReader::new(std::fs::File::open(&args.file1)?))
        };

        // 打开第二个文件
        let input2 = if args.file2 == "-" {
            BufferedInput::Stdin(io::BufReader::new(io::stdin()))
        } else {
            BufferedInput::File(io::BufReader::new(std::fs::File::open(&args.file2)?))
        };

        // 确定字段分隔符（默认为空格）
        let separator = args.separator.unwrap_or(' ');

        // 构建第一个文件的哈希表（只存储字段，不存储整行）
        let mut file1_map: HashMap<String, Vec<Vec<String>>> = HashMap::new();
        
        for (line_num, line) in input1.lines().enumerate() {
            let line = line?;
            let fields = split_fields(&line, separator);
            
            if fields.len() < args.field1 {
                if args.verbose {
                    eprintln!("Warning: line {} in file1 has only {} fields, skipping", line_num + 1, fields.len());
                }
                continue;
            }
            
            let key = if args.ignore_case {
                fields[args.field1 - 1].to_lowercase()
            } else {
                fields[args.field1 - 1].to_string()
            };
            
            file1_map.entry(key).or_default().push(fields);
        }

        // 处理第二个文件并输出结果
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        
        for (line_num, line) in input2.lines().enumerate() {
            let line = line?;
            let fields2 = split_fields(&line, separator);
            
            if fields2.len() < args.field2 {
                if args.verbose {
                    eprintln!("Warning: line {} in file2 has only {} fields, skipping", line_num + 1, fields2.len());
                }
                continue;
            }
            
            let key = if args.ignore_case {
                fields2[args.field2 - 1].to_lowercase()
            } else {
                fields2[args.field2 - 1].to_string()
            };
            
            if let Some(matching_entries) = file1_map.get(&key) {
                for fields1 in matching_entries {
                    let output_line = if let Some(format) = &args.output_format {
                        format_output(format, fields1, &fields2, separator, args.empty)
                    } else {
                        // 默认行为：连接两个文件的字段，但跳过连接字段（去重）
                        let mut all_fields = Vec::new();
                        
                        // 添加第一个文件的所有字段
                        all_fields.extend(fields1.iter().cloned());
                        
                        // 添加第二个文件的字段，跳过连接字段
                        for (i, field) in fields2.iter().enumerate() {
                            if i != args.field2 - 1 {
                                all_fields.push(field.clone());
                            }
                        }
                        
                        join_fields(&all_fields, separator)
                    };
                    
                    writeln!(handle, "{}", output_line)?;
                }
            } else if args.unmatched2 {
                // 输出第二个文件中未匹配的行
                let output_line = if args.empty {
                    // 为缺失的第一个文件字段创建空值
                    let empty_fields = vec!["".to_string(); fields2.len()];
                    join_fields(&empty_fields, separator)
                } else {
                    line.clone()
                };
                writeln!(handle, "{}", output_line)?;
            }
        }

        // 输出第一个文件中未匹配的行（如果指定）
        if args.unmatched1 {
            for (_key, entries) in file1_map {
                for fields1 in entries {
                    let output_line = if args.empty {
                        // 为缺失的第二个文件字段创建空值
                        let empty_fields = vec!["".to_string(); fields1.len()];
                        join_fields(&empty_fields, separator)
                    } else {
                        join_fields(&fields1, separator)
                    };
                    writeln!(handle, "{}", output_line)?;
                }
            }
        }

        Ok(())
    }
}

/// 按分隔符分割字段
fn split_fields(line: &str, separator: char) -> Vec<String> {
    if separator == ' ' {
        // 对于空格分隔符，处理连续空格
        line.split_whitespace().map(|s| s.to_string()).collect()
    } else {
        line.split(separator).map(|s| s.to_string()).collect()
    }
}

/// 根据格式字符串格式化输出
fn format_output(format: &str, fields1: &[String], fields2: &[String], separator: char, empty: bool) -> String { todo!() }

/// 连接字段为字符串
fn join_fields(fields: &[String], separator: char) -> String { todo!() }

#[cfg(test)]
mod test;
