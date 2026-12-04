use std::process::Command;

// 运行 id 命令并捕获输出
fn run_id_command(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("target/debug/cu-coreutils")
        .arg("id")
        .args(args)
        .output()?;
    if !output.status.success() {
        return Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

#[test]
fn test_id_default() -> Result<(), Box<dyn std::error::Error>> { todo!() }

#[test]
fn test_id_user_flag() -> Result<(), Box<dyn std::error::Error>> { todo!() }

#[test]
fn test_id_group_flag() -> Result<(), Box<dyn std::error::Error>> { todo!() }