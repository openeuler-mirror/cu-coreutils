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
fn test_id_default() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_id_command(&[])?;
    // 检查输出包含 "uid=" "gid=" "groups="
    assert!(output.contains("uid="));
    assert!(output.contains("gid="));
    assert!(output.contains("groups="));
    Ok(())
}

#[test]
fn test_id_user_flag() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_id_command(&["-u"])?;
    // 应为数字
    assert!(output.chars().all(|c| c.is_ascii_digit()));
    Ok(())
}

#[test]
fn test_id_group_flag() -> Result<(), Box<dyn std::error::Error>> {
    let output = run_id_command(&["-g"])?;
    assert!(output.chars().all(|c| c.is_ascii_digit()));
    Ok(())
}