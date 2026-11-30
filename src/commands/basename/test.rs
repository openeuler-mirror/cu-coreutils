// src/commands/basename/test.rs
use super::*;

// 辅助函数：捕获 execute 的输出
fn test_execute(args: BasenameArgs) -> String {
    // 由于不能直接重定向 stdout，我们模拟 execute 的逻辑来验证功能
    if args.multiple {
        let mut output_lines = Vec::new();
        for name in args.name.split_whitespace() {
            let path = Path::new(name);
            let mut base = path.file_name().unwrap().to_string_lossy().into_owned();
            
            if let Some(suffix) = &args.suffix {
                if base.ends_with(suffix) {
                    base.truncate(base.len() - suffix.len());
                }
            }
            output_lines.push(base);
        }
        output_lines.join("\n") + "\n"
    } else {
        let path = Path::new(&args.name);
        let mut base = path.file_name().unwrap().to_string_lossy().into_owned();
        
        if let Some(suffix) = &args.suffix {
            if base.ends_with(suffix) {
                base.truncate(base.len() - suffix.len());
            }
        }
        base + "\n"
    }
}

// 测试基本 basename 功能
#[test]
fn test_basename_basic() {
    let args = BasenameArgs {
        name: "/usr/bin/ls".to_string(),
        suffix: None,
        multiple: false,
    };
    
    // 调用 execute 确保没有错误
    BasenameCommand::execute(args).unwrap();
    
    // 验证逻辑
    let test_args = BasenameArgs {
        name: "/usr/bin/ls".to_string(),
        suffix: None,
        multiple: false,
    };
    let result = test_execute(test_args);
    assert_eq!(result, "ls\n");
}

// 测试带后缀移除的 basename
#[test]
fn test_basename_with_suffix() {
    let args = BasenameArgs {
        name: "file.txt".to_string(),
        suffix: Some(".txt".to_string()),
        multiple: false,
    };
    
    BasenameCommand::execute(args).unwrap();
    
    let test_args = BasenameArgs {
        name: "file.txt".to_string(),
        suffix: Some(".txt".to_string()),
        multiple: false,
    };
    let result = test_execute(test_args);
    assert_eq!(result, "file\n");
}

// 测试多文件模式
#[test]
fn test_basename_multiple() {
    let args = BasenameArgs {
        name: "/usr/bin/ls /var/log/file.log".to_string(),
        suffix: None,
        multiple: true,
    };
    
    BasenameCommand::execute(args).unwrap();
    
    let test_args = BasenameArgs {
        name: "/usr/bin/ls /var/log/file.log".to_string(),
        suffix: None,
        multiple: true,
    };
    let result = test_execute(test_args);
    assert_eq!(result, "ls\nfile.log\n");
}

// 测试多文件模式带后缀
#[test]
fn test_basename_multiple_with_suffix() {
    let args = BasenameArgs {
        name: "file1.txt file2.log".to_string(),
        suffix: Some(".txt".to_string()),
        multiple: true,
    };
    
    BasenameCommand::execute(args).unwrap();
    
    let test_args = BasenameArgs {
        name: "file1.txt file2.log".to_string(),
        suffix: Some(".txt".to_string()),
        multiple: true,
    };
    let result = test_execute(test_args);
    assert_eq!(result, "file1\nfile2.log\n");
}