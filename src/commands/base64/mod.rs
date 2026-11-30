// mod.rs
mod args;
pub use args::Base64Args;
use utilslib::command::Command;
use std::error::Error;
use std::fs;
use std::io::{self, Read, Write};
use base64::{Engine as _, engine::general_purpose};

pub struct Base64Command;

impl Command for Base64Command {
    type Args = Base64Args;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        // 读取输入数据
        let mut input_data = Vec::new();
        match args.file {
            Some(file) => {
                fs::File::open(&file)?.read_to_end(&mut input_data)?;
            }
            None => {
                io::stdin().read_to_end(&mut input_data)?;
            }
        }

        // 处理数据
        let result = if args.decode {
        // 解码模式
        let decoded = if args.ignore_garbage {
            general_purpose::STANDARD.decode(input_data)
                .map_err(|e| e.to_string())?
        } else {
            general_purpose::STANDARD.decode(input_data)
                .map_err(|e| format!("Invalid base64 input: {}", e))?
        };
        String::from_utf8(decoded)?
    } else {
        // 编码模式
        general_purpose::STANDARD.encode(&input_data)
    };

        // 输出结果
        io::stdout().write_all(result.as_bytes())?;
        
        Ok(())
    }
}


#[cfg(test)]
mod test;