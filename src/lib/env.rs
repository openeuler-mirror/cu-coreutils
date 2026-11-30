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
) -> HashMap<String, OsString> { todo!() }

/// 执行命令（带环境变量）
pub fn exec_with_env(
    cmd: &[String],
    env: &HashMap<String, OsString>,
) -> std::io::Result<()> { todo!() }