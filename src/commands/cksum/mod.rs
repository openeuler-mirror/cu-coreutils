mod args;
pub use args::CksumArgs;
use utilslib::command::Command;
use utilslib::io::{InputSource, read_all, process_stream};
use std::error::Error;

// 大小阈值（可根据实际情况调整）
const SMALL_FILE_THRESHOLD: u64 = 1024 * 1024; // 1MB

pub struct CksumCommand;

impl Command for CksumCommand {
    type Args = CksumArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        for filename in &args.files {
            let input = InputSource::from_path_or_stdin(filename)?;
            let (crc, bytes) = if is_small_file(&input)? {
                calculate_gnu_cksum_memory(input)?
            } else {
                calculate_gnu_cksum_stream(input)?
            };
            println!("{} {} {}", crc, bytes, filename);
        }
        Ok(())
    }
}

/// 判断是否小文件（不包括stdin）
fn is_small_file(input: &InputSource) -> Result<bool, Box<dyn Error>> {
    match input {
        InputSource::File(f) => {
            let metadata = f.metadata()?;
            Ok(metadata.len() <= SMALL_FILE_THRESHOLD)
        },
        InputSource::Stdin(_) => Ok(false), // stdin总是用流式处理
    }
}

/// 内存模式（小文件专用）
fn calculate_gnu_cksum_memory(input: InputSource) -> Result<(u32, u64), Box<dyn Error>> {
    let data = read_all(input)?;
    let bytes = data.len() as u64;
    let crc = calculate_crc(&data);
    Ok((crc, bytes))
}

/// 流模式（大文件专用）
fn calculate_gnu_cksum_stream(input: InputSource) -> Result<(u32, u64), Box<dyn Error>> {
    static CRC_TABLE: [u32; 256] = make_gnu_crc_table();
    let mut crc = 0u32;
    let mut bytes = 0u64;

    process_stream(input, |chunk| {
        bytes += chunk.len() as u64;
        for &byte in chunk {
            crc = (crc << 8) ^ CRC_TABLE[((crc >> 24) as u8 ^ byte) as usize];
        }
    })?;

    // 处理文件长度字节
    let mut n = bytes;
    while n > 0 {
        crc = (crc << 8) ^ CRC_TABLE[((crc >> 24) as u8 ^ (n as u8)) as usize];
        n >>= 8;
    }

    Ok((!crc, bytes))
}

/// 共享的CRC计算逻辑
fn calculate_crc(data: &[u8]) -> u32 {
    static CRC_TABLE: [u32; 256] = make_gnu_crc_table();
    let mut crc = 0u32;
    for &byte in data {
        crc = (crc << 8) ^ CRC_TABLE[((crc >> 24) as u8 ^ byte) as usize];
    }
    let mut n = data.len() as u64;
    while n > 0 {
        crc = (crc << 8) ^ CRC_TABLE[((crc >> 24) as u8 ^ (n as u8)) as usize];
        n >>= 8;
    }
    !crc
}

/// GNU 兼容的 CRC32 表生成（IEEE 802.3 多项式）
/// GNU 兼容的 CRC32 表生成（IEEE 802.3 多项式）
const fn make_gnu_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0usize; // 显式声明为 usize 用于索引
    
    while i < 256 {
        let mut crc = (i as u32) << 24; // 显式转换为 u32 后再位移
        let mut j = 0;
        
        while j < 8 {
            crc = if (crc & 0x80000000) != 0 {
                (crc << 1) ^ 0x04C11DB7
            } else {
                crc << 1
            };
            j += 1;
        }
        
        table[i] = crc;
        i += 1;
    }
    
    table
}

#[cfg(test)]
mod test;