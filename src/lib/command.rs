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
    
    pub fn register<C: Command + 'static>(&mut self, name: &str) {
        // hashmap注册，把命令作为key存进去，后面的被装箱的闭包（匿名函数）定义了命令被调用时的行为
        self.commands.insert(name.to_string(), Box::new(|| {
            // 获取原始参数并跳过第一个（命令名）
            let args: Vec<String> = std::env::args().collect();
            // 明确从第二个参数开始解析
            let args = C::Args::parse_from(args.iter().skip(1)); // 跳过命令名
            C::execute(args)
        }));
    }
    
    pub fn execute(&self, name: &str) -> Result<(), Box<dyn Error>> {
        if let Some(cmd) = self.commands.get(name) {
            cmd()   // cmd实际上就是上面注册的闭包，也就是命令对应的操作开始执行
        } else {
            Err(format!("Command not found: {}", name).into())
        }
    }
}