// // src/commands/chcon/test.rs
// use super::*;
// use std::fs::File;
// use tempfile::tempdir;
// use std::sync::Mutex;
// use lazy_static::lazy_static;

// // 模拟SELinux状态的全局变量
// lazy_static! {
//     static ref MOCK_SELINUX_ENABLED: Mutex<bool> = Mutex::new(true);
//     static ref MOCK_FILE_CONTEXTS: Mutex<std::collections::HashMap<String, String>> = 
//         Mutex::new(std::collections::HashMap::new());
// }

// // 模拟SELinux函数
// mod mock_selinux {
//     use super::*;
//     use std::ffi::CString;
//     use libc::{c_char, c_int};

//     #[no_mangle]
//     pub unsafe extern "C" fn setfilecon(path: *const c_char, context: *const c_char) -> c_int {
//         let path_str = std::ffi::CStr::from_ptr(path).to_string_lossy().into_owned();
//         let context_str = std::ffi::CStr::from_ptr(context).to_string_lossy().into_owned();
        
//         let mut contexts = MOCK_FILE_CONTEXTS.lock().unwrap();
//         contexts.insert(path_str, context_str);
//         0 // 成功
//     }

//     #[no_mangle]
//     pub unsafe extern "C" fn getfilecon(path: *const c_char, context: *mut *mut c_char) -> c_int {
//         let path_str = std::ffi::CStr::from_ptr(path).to_string_lossy().into_owned();
        
//         let contexts = MOCK_FILE_CONTEXTS.lock().unwrap();
//         if let Some(ctx) = contexts.get(&path_str) {
//             // 分配内存并复制字符串
//             let c_context = CString::new(ctx.as_str()).unwrap();
//             let ptr = libc::malloc(c_context.as_bytes_with_nul().len()) as *mut c_char;
//             std::ptr::copy_nonoverlapping(c_context.as_ptr(), ptr, c_context.as_bytes_with_nul().len());
//             *context = ptr;
//             ctx.len() as c_int
//         } else {
//             -1 // 失败
//         }
//     }

//     #[no_mangle]
//     pub unsafe extern "C" fn freecon(context: *mut c_char) {
//         if !context.is_null() {
//             libc::free(context as *mut libc::c_void);
//         }
//     }

//     #[no_mangle]
//     pub unsafe extern "C" fn security_getenforce() -> c_int {
//         if *MOCK_SELINUX_ENABLED.lock().unwrap() {
//             1 // 强制模式
//         } else {
//             -1 // SELinux禁用
//         }
//     }
// }

// // 在测试中替换真正的SELinux函数
// #[cfg(test)]
// #[link(name = "c")]
// extern "C" {
//     // 这些声明会被mock_selinux中的实现覆盖
//     fn _setfilecon(path: *const libc::c_char, context: *const libc::c_char) -> libc::c_int;
//     fn _getfilecon(path: *const libc::c_char, context: *mut *mut libc::c_char) -> libc::c_int;
//     fn _freecon(context: *mut libc::c_char);
//     fn _security_getenforce() -> libc::c_int;
// }

// // 测试基本 chcon 功能
// #[test]
// fn test_chcon_basic() -> Result<(), Box<dyn Error>> {
//     // 设置模拟环境
//     *MOCK_SELINUX_ENABLED.lock().unwrap() = true;
//     MOCK_FILE_CONTEXTS.lock().unwrap().clear();

//     // 创建临时文件
//     let temp_dir = tempdir()?;
//     let file_path = temp_dir.path().join("testfile");
//     File::create(&file_path)?;

//     let file_str = file_path.to_str().unwrap().to_string();
//     let context = "user_u:object_r:test_t:s0";

//     // 调用 execute 函数
//     let args = ChconArgs {
//         context: Some(context.to_string()),
//         files: vec![file_str.clone()],
//         recursive: false,
//         reference: None,
//         verbose: false,
//     };

//     ChconCommand::execute(args)?;

//     // 验证上下文是否被设置
//     let contexts = MOCK_FILE_CONTEXTS.lock().unwrap();
//     assert!(contexts.contains_key(&file_str));
//     assert_eq!(contexts.get(&file_str).unwrap(), context);

//     Ok(())
// }

// // 测试参考文件功能
// #[test]
// fn test_chcon_reference() -> Result<(), Box<dyn Error>> {
//     *MOCK_SELINUX_ENABLED.lock().unwrap() = true;
//     MOCK_FILE_CONTEXTS.lock().unwrap().clear();

//     // 创建两个临时文件
//     let temp_dir = tempdir()?;
//     let ref_file = temp_dir.path().join("reffile");
//     let target_file = temp_dir.path().join("targetfile");
    
//     File::create(&ref_file)?;
//     File::create(&target_file)?;

//     let ref_str = ref_file.to_str().unwrap().to_string();
//     let target_str = target_file.to_str().unwrap().to_string();

//     // 先设置参考文件的上下文
//     let ref_context = "user_u:object_r:ref_t:s0";
//     let mut contexts = MOCK_FILE_CONTEXTS.lock().unwrap();
//     contexts.insert(ref_str.clone(), ref_context.to_string());
//     drop(contexts);

//     // 使用参考文件调用 execute
//     let args = ChconArgs {
//         context: None,
//         files: vec![target_str.clone()],
//         recursive: false,
//         reference: Some(ref_str),
//         verbose: false,
//     };

//     ChconCommand::execute(args)?;

//     // 验证目标文件获得了参考文件的上下文
//     let contexts = MOCK_FILE_CONTEXTS.lock().unwrap();
//     assert_eq!(contexts.get(&target_str).unwrap(), ref_context);

//     Ok(())
// }

// // 测试递归功能
// #[test]
// fn test_chcon_recursive() -> Result<(), Box<dyn Error>> {
//     *MOCK_SELINUX_ENABLED.lock().unwrap() = true;
//     MOCK_FILE_CONTEXTS.lock().unwrap().clear();

//     // 创建临时目录结构
//     let temp_dir = tempdir()?;
//     let sub_dir = temp_dir.path().join("subdir");
//     std::fs::create_dir(&sub_dir)?;

//     let file1 = temp_dir.path().join("file1");
//     let file2 = sub_dir.join("file2");

//     File::create(&file1)?;
//     File::create(&file2)?;

//     let dir_str = temp_dir.path().to_str().unwrap().to_string();
//     let context = "user_u:object_r:test_dir_t:s0";

//     // 调用递归 execute
//     let args = ChconArgs {
//         context: Some(context.to_string()),
//         files: vec![dir_str.clone()],
//         recursive: true,
//         reference: None,
//         verbose: false,
//     };

//     ChconCommand::execute(args)?;

//     // 验证所有文件都被设置了上下文
//     let contexts = MOCK_FILE_CONTEXTS.lock().unwrap();
//     assert!(contexts.contains_key(&dir_str));
//     assert!(contexts.contains_key(&file1.to_str().unwrap().to_string()));
//     assert!(contexts.contains_key(&file2.to_str().unwrap().to_string()));

//     Ok(())
// }

// // 测试SELinux禁用的情况
// #[test]
// fn test_chcon_selinux_disabled() {
//     *MOCK_SELINUX_ENABLED.lock().unwrap() = false;
//     MOCK_FILE_CONTEXTS.lock().unwrap().clear();

//     let temp_dir = tempdir().unwrap();
//     let file_path = temp_dir.path().join("testfile");
//     File::create(&file_path).unwrap();

//     let file_str = file_path.to_str().unwrap().to_string();
//     let context = "user_u:object_r:test_t:s0";

//     let args = ChconArgs {
//         context: Some(context.to_string()),
//         files: vec![file_str],
//         recursive: false,
//         reference: None,
//         verbose: false,
//     };

//     let result = ChconCommand::execute(args);
//     assert!(result.is_err());
//     assert!(result.unwrap_err().to_string().contains("SELinux未启用"));
// }

// // 测试未指定上下文的情况
// #[test]
// fn test_chcon_no_context() {
//     *MOCK_SELINUX_ENABLED.lock().unwrap() = true;
//     MOCK_FILE_CONTEXTS.lock().unwrap().clear();

//     let temp_dir = tempdir().unwrap();
//     let file_path = temp_dir.path().join("testfile");
//     File::create(&file_path).unwrap();

//     let file_str = file_path.to_str().unwrap().to_string();

//     let args = ChconArgs {
//         context: None,
//         files: vec![file_str],
//         recursive: false,
//         reference: None, // 既没有context也没有reference
//         verbose: false,
//     };

//     let result = ChconCommand::execute(args);
//     assert!(result.is_err());
//     assert!(result.unwrap_err().to_string().contains("必须指定上下文或参考文件"));
// }

// // 测试详细输出模式
// #[test]
// fn test_chcon_verbose() -> Result<(), Box<dyn Error>> {
//     *MOCK_SELINUX_ENABLED.lock().unwrap() = true;
//     MOCK_FILE_CONTEXTS.lock().unwrap().clear();

//     let temp_dir = tempdir()?;
//     let file_path = temp_dir.path().join("testfile");
//     File::create(&file_path)?;

//     let file_str = file_path.to_str().unwrap().to_string();
//     let context = "user_u:object_r:test_t:s0";

//     let args = ChconArgs {
//         context: Some(context.to_string()),
//         files: vec![file_str.clone()],
//         recursive: false,
//         reference: None,
//         verbose: true, // 启用详细模式
//     };

//     // 这里主要测试不会panic，实际输出需要捕获stdout来验证
//     ChconCommand::execute(args)?;

//     // 验证上下文确实被设置了
//     let contexts = MOCK_FILE_CONTEXTS.lock().unwrap();
//     assert!(contexts.contains_key(&file_str));

//     Ok(())
// }

// // 测试多文件处理
// #[test]
// fn test_chcon_multiple_files() -> Result<(), Box<dyn Error>> {
//     *MOCK_SELINUX_ENABLED.lock().unwrap() = true;
//     MOCK_FILE_CONTEXTS.lock().unwrap().clear();

//     let temp_dir = tempdir()?;
//     let file1 = temp_dir.path().join("file1");
//     let file2 = temp_dir.path().join("file2");
//     let file3 = temp_dir.path().join("file3");

//     File::create(&file1)?;
//     File::create(&file2)?;
//     File::create(&file3)?;

//     let files = vec![
//         file1.to_str().unwrap().to_string(),
//         file2.to_str().unwrap().to_string(),
//         file3.to_str().unwrap().to_string(),
//     ];

//     let context = "user_u:object_r:test_t:s0";

//     let args = ChconArgs {
//         context: Some(context.to_string()),
//         files: files.clone(),
//         recursive: false,
//         reference: None,
//         verbose: false,
//     };

//     ChconCommand::execute(args)?;

//     // 验证所有文件都被设置了上下文
//     let contexts = MOCK_FILE_CONTEXTS.lock().unwrap();
//     for file in files {
//         assert!(contexts.contains_key(&file));
//         assert_eq!(contexts.get(&file).unwrap(), context);
//     }

//     Ok(())
// }