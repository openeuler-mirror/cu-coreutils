// src/lib/io/csplit/mod.rs
mod args;
pub use args::CsplitArgs;
use utilslib::command::Command;
use utilslib::io::{BufferedInput, path_exists};
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, Write};
use regex::Regex;

pub struct CsplitCommand;

impl Command for CsplitCommand {
    type Args = CsplitArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        // 复用 io.rs 中的路径检查
        if args.file != "-" && !path_exists(&args.file) {
            return Err(format!("csplit: '{}': No such file", args.file).into());
        }

        // 复用 BufferedInput 处理输入
        let mut input = BufferedInput::from_path_or_stdin(&args.file)?;
        let rules = parse_rules(&args.rules)?; // ←这里改为 patterns
        split_file(&mut input, &rules, &args)
    }
}

// 私有辅助函数
#[derive(Debug)]
enum SplitRule {
    Include(Regex),
    #[allow(dead_code)]
    Exclude(Regex),
    #[allow(dead_code)]
    LineNumber(u64),  // 预留行号分割功能
    #[allow(dead_code)]
    Repeat(usize),    // 预留重复计数功能
    #[allow(dead_code)]
    Offset(i64),      // 预留偏移量功能
}

fn parse_rules(rules: &[String]) -> Result<Vec<SplitRule>, Box<dyn Error>> {
    rules.iter().map(|rule| {
        if let Some(pat) = rule.strip_prefix('/').and_then(|s| s.strip_suffix('/')) {
            Ok(SplitRule::Include(Regex::new(pat)?))
        } else if let Some(pat) = rule.strip_prefix('%').and_then(|s| s.strip_suffix('%')) {
            Ok(SplitRule::Exclude(Regex::new(pat)?))
        } else if let Some(num) = rule.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            Ok(SplitRule::Repeat(num.parse()?))
        } else if let Ok(num) = rule.parse::<u64>() {
            Ok(SplitRule::LineNumber(num))
        } else if let Ok(offset) = rule.parse::<i64>() {
            Ok(SplitRule::Offset(offset))
        } else {
            Err(format!("csplit: malformed rule: '{}'", rule).into())
        }
    }).collect()
}

fn split_file(
    input: &mut BufferedInput,
    rules: &[SplitRule],
    args: &CsplitArgs,
) -> Result<(), Box<dyn Error>> {
    // 读取所有行
    let mut lines = Vec::new();
    let mut buf = String::new();
    while input.read_line(&mut buf)? > 0 {
        lines.push(buf.clone());
        buf.clear();
    }
    // 计算所有分割点（行号或正则匹配行）
    let mut split_indices = Vec::new();
    let mut current = 0;
    
    for (ri, rule) in rules.iter().enumerate() {
        match rule {
            SplitRule::LineNumber(n) => {
                let idx = (*n).saturating_sub(1) as usize;
                split_indices.push(idx);
                current = idx;
            }
            SplitRule::Include(re) => {
                let mut found = false;
                // 从 current 位置开始搜索（包含 current）
                for (i, line) in lines.iter().enumerate().skip(current) {
                    if re.is_match(line) {
                        split_indices.push(i);
                        current = i + 1;  // 下次搜索从匹配行的下一行开始
                        found = true;
                        continue;
                    }
                }
                if !found {
                    return Err("csplit: pattern not found".into());
                }
            }
            _ => {
                println!("规则 {}: 未实现类型 {:?}", ri, rule);
            }
        }
    }
    
    split_indices.push(lines.len()); // 最后一个分割点

    // 按分割点写入文件
    let mut start = 0;
    let mut output_stats = vec![];
    for (i, &end) in split_indices.iter().enumerate() {
        let filename = get_output_path(&args.prefix, i as u32, args.digits);
        let mut file = File::create(&filename)?;
        let mut size = 0;
        for line in &lines[start..end] {
            file.write_all(line.as_bytes())?;
            size += line.len();
        }
        output_stats.push((filename.clone(), size));
        start = end;
    }

    // 输出统计信息
    if !args.silent {
        for (filename, size) in output_stats {
            println!("{} {}", size, filename);
        }
    }

    Ok(())
}


/// 获取输出路径（带数字格式化）
fn get_output_path(prefix: &str, count: u32, digits: u8) -> String {
    format!("{}{:0width$}", prefix, count, width = digits as usize)
}

#[cfg(test)]
mod test;