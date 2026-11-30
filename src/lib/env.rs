use std::collections::HashMap;
use std::ffi::OsString;
use std::os::unix::process::CommandExt;

/// 获取当前环境变量快照
pub fn current_env() -> HashMap<String, OsString> {
    std::env::vars_os()
        .map(|(k, v)| (k.into_string().unwrap(), v))
        .collect()
}

/// 创建新环境（根据参数修改）
pub fn prepare_env(
    base: &HashMap<String, OsString>,
    ignore: bool,
    unset: &[String],
) -> HashMap<String, OsString> {
    let mut env = if ignore {
        HashMap::new()  // -i 模式清空环境
    } else {
        base.clone()   // 否则继承当前环境
    };

    // 处理 -u 参数
    for var in unset {
        env.remove(var);
    }

    env
}

/// 执行命令（带环境变量）
pub fn exec_with_env(
    cmd: &[String],
    env: &HashMap<String, OsString>,
) -> std::io::Result<()> {
    if cmd.is_empty() {
        // 无命令时打印环境变量
        for (k, v) in env {
            println!("{}={}", k, v.to_string_lossy());
        }
        return Ok(());
    }

    let (program, args) = cmd.split_first().unwrap();
    let _ = std::process::Command::new(program)
        .args(args)
        .env_clear()
        .envs(env)
        .exec();  // 完全替换当前进程

    // 只有出错才会执行到这里
    Err(std::io::Error::last_os_error())
}