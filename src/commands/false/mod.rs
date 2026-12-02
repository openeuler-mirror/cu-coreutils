// src/commands/true/mod.rs
use utilslib::command::Command;
use clap::Parser;
use std::error::Error;

// 空参数结构体（因为 true 不接受参数）
#[derive(Parser, Debug)]
pub struct FalseArgs;

pub struct FalseCommand;

impl Command for FalseCommand {
    type Args = FalseArgs;

    fn execute(_: Self::Args) -> Result<(), Box<dyn Error>> {
        Err("".into()) // 返回非零状态码)
    }
}

#[cfg(test)]
mod test;