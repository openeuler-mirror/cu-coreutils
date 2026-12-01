// mod.rs
mod args;
pub use args::DdArgs;
use utilslib::command::Command;
use std::error::Error;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write, Seek, SeekFrom};
use std::collections::HashMap;

pub struct DdCommand;

impl Command for DdCommand {
    type Args = DdArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        // 解析 key=value 格式的参数
        let params = parse_dd_operands(&args.operands)?;
        
        // 获取参数值
        let bs = params.get("bs").map(|s| s.as_str());
        let count = params.get("count").map(|s| s.as_str());
        let ibs = params.get("ibs").map(|s| s.as_str());
        let if_ = params.get("if").map(|s| s.as_str());
        let obs = params.get("obs").map(|s| s.as_str());
        let of = params.get("of").map(|s| s.as_str());
        let seek = params.get("seek").map(|s| s.as_str());
        let skip = params.get("skip").map(|s| s.as_str());

        // Parse block sizes with support for suffix multipliers
        let (ibs_val, obs_val) = if let Some(bs_str) = bs {
            let bs = parse_size(bs_str)?;
            (bs, bs)
        } else {
            let ibs = parse_size(ibs.unwrap_or("512"))?;
            let obs = parse_size(obs.unwrap_or("512"))?;
            (ibs, obs)
        };

        // Parse count, skip, seek
        let count_val = count.map(parse_size).transpose()?;
        let skip_val = skip.map(parse_size).transpose()?;
        let seek_val = seek.map(parse_size).transpose()?;

        // 检查必需的参数
        let if_path = if_.ok_or("if parameter is required")?;
        let of_path = of.ok_or("of parameter is required")?;

        // Handle input
        let mut input: Box<dyn Read> = if if_path == "-" {
            if skip_val.is_some() {
                return Err("skip option not supported with stdin".into());
            }
            Box::new(io::stdin())
        } else {
            let mut file = File::open(if_path)?;
            // Handle skip for files
            if let Some(skip_blocks) = skip_val {
                file.seek(SeekFrom::Start(skip_blocks * ibs_val))?;
            }
            Box::new(file)
        };

        // Handle output
        let mut output: Box<dyn Write> = if of_path == "-" {
            if seek_val.is_some() {
                return Err("seek option not supported with stdout".into());
            }
            Box::new(io::stdout())
        } else {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(of_path)?;
            // Handle seek for files
            if let Some(seek_blocks) = seek_val {
                file.seek(SeekFrom::Start(seek_blocks * obs_val))?;
            }
            Box::new(file)
        };

        // Copy data
        let mut total_copied = 0;
        let mut input_buf = vec![0u8; ibs_val as usize];
        let mut output_buf = vec![0u8; obs_val as usize];

        loop {
            // Read input block
            let bytes_read = input.read(&mut input_buf)?;
            if bytes_read == 0 {
                break; // EOF
            }

            // Handle partial read for last block
            let data_to_copy = if bytes_read < input_buf.len() {
                &input_buf[..bytes_read]
            } else {
                &input_buf
            };

            // Write output block
            if data_to_copy.len() <= output_buf.len() {
                output_buf[..data_to_copy.len()].copy_from_slice(data_to_copy);
                output.write_all(&output_buf[..data_to_copy.len()])?;
            } else {
                // This shouldn't happen with proper ibs/obs handling
                output.write_all(data_to_copy)?;
            }

            total_copied += 1;

            // Check count limit
            if let Some(count_limit) = count_val {
                if total_copied >= count_limit {
                    break;
                }
            }
        }

        Ok(())
    }
}

/// 解析 dd 命令的 key=value 格式参数
fn parse_dd_operands(operands: &[String]) -> Result<HashMap<String, String>, Box<dyn Error>> {
    let mut params = HashMap::new();
    
    for operand in operands {
        if let Some((key, value)) = operand.split_once('=') {
            params.insert(key.to_lowercase(), value.to_string());
        } else {
            return Err(format!("invalid operand format: {}", operand).into());
        }
    }
    
    Ok(params)
}

/// Parse size with suffix multipliers (c=1, w=2, b=512, K=1024, etc.)
fn parse_size(size_str: &str) -> Result<u64, Box<dyn Error>> {
    let s = size_str.trim();
    if s.is_empty() {
        return Err("Empty size string".into());
    }

    // Check if it ends with a suffix
    let (num_str, multiplier) = if let Some(stripped) = s.strip_suffix('c') {
        (stripped, 1)
    } else if let Some(stripped) = s.strip_suffix('w') {
        (stripped, 2)
    } else if let Some(stripped) = s.strip_suffix('b') {
        (stripped, 512)
    } else if let Some(stripped) = s.strip_suffix('K') {
        (stripped, 1024)
    } else if let Some(stripped) = s.strip_suffix('M') {
        (stripped, 1024 * 1024)
    } else if let Some(stripped) = s.strip_suffix('G') {
        (stripped, 1024 * 1024 * 1024)
    } else if let Some(stripped) = s.strip_suffix("kB") {
        (stripped, 1000)
    } else if let Some(stripped) = s.strip_suffix("MB") {
        (stripped, 1000 * 1000)
    } else if let Some(stripped) = s.strip_suffix("GB") {
        (stripped, 1000 * 1000 * 1000)
    } else {
        (s, 1) // No suffix, assume bytes
    };

    let num: u64 = num_str.parse()?;
    Ok(num * multiplier)
}

#[cfg(test)]
mod test;