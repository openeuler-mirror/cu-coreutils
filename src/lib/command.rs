use clap::Parser;
use std::error::Error;

pub trait Command {  //trait:定义一组类型必须实现的方法和关联类型；
    type Args: Parser + Send + Sync;  //关联类型：Parser：来自 clap，表示可解析命令行参数
                            //Send + Sync：线程安全标记（可在多线程间传递和共享）
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>>; 
}

type CommandFn = Box<dyn Fn() -> Result<(), Box<dyn Error>>>;

#[derive(Default)]
pub struct CommandRegistry {
    commands: std::collections::HashMap<String, CommandFn>,
}

impl CommandRegistry {
    fn default() -> Self {
        Self {
            commands: std::collections::HashMap::new(),
        }
    }
}

impl CommandRegistry {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn register<C: Command + 'static>(&mut self, name: &str) { todo!() }
    
    pub fn execute(&self, name: &str) -> Result<(), Box<dyn Error>> { todo!() }
}