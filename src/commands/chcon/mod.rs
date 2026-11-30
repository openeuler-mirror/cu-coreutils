// // mod.rs
// mod args;
// pub use args::ChconArgs;
// use utilslib::command::Command;
// use std::error::Error;
// use std::ffi::CString;
// use std::fs;
// use std::path::Path;
// use libc::{c_char, c_int};

// pub struct ChconCommand;

// // 在 mod.rs 顶部添加
// #[cfg(any(target_os = "linux", target_os = "android"))]
// extern "C" {
//     fn setfilecon(path: *const c_char, context: *const c_char) -> c_int;
//     fn getfilecon(path: *const c_char, context: *mut *mut c_char) -> c_int;
//     fn freecon(context: *mut c_char);
//     fn security_getenforce() -> c_int;
// }

// #[cfg(not(any(target_os = "linux", target_os = "android")))]
// compile_error!("This crate only supports Linux and Android systems with SELinux");

// impl Command for ChconCommand {
//     type Args = ChconArgs;
    
//     fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
//         // 检查SELinux是否启用
//         if unsafe { security_getenforce() } < 0 {
//             return Err("SELinux未启用或不可用".into());
//         }

//         // 获取目标安全上下文
//         let target_context = if let Some(ref_file) = &args.reference {
//             get_file_context(ref_file)?
//         } else if let Some(context) = &args.context {
//             context.clone()
//         } else {
//             return Err("必须指定上下文或参考文件".into());
//         };

//         // 处理所有文件
//         for file in &args.files {
//             if args.recursive {
//                 change_context_recursive(file, &target_context, args.verbose)?;
//             } else {
//                 set_file_context(file, &target_context, args.verbose)?;
//             }
//         }
        
//         Ok(())
//     }
// }

// /// 获取文件的安全上下文
// fn get_file_context(file_path: &str) -> Result<String, Box<dyn Error>> {
//     let path_cstr = CString::new(file_path)?;
//     let mut context_ptr: *mut c_char = std::ptr::null_mut();
    
//     unsafe {
//         let result = getfilecon(path_cstr.as_ptr(), &mut context_ptr);
//         if result < 0 {
//             return Err(format!("无法获取文件 '{}' 的安全上下文", file_path).into());
//         }
        
//         if context_ptr.is_null() {
//             return Err("获取的安全上下文为空".into());
//         }
        
//         let context_str = std::ffi::CStr::from_ptr(context_ptr)
//             .to_str()?
//             .to_string();
        
//         freecon(context_ptr);
        
//         Ok(context_str)
//     }
// }

// /// 设置文件的安全上下文
// fn set_file_context(file_path: &str, context: &str, verbose: bool) -> Result<(), Box<dyn Error>> {
//     let path = Path::new(file_path);
    
//     // 检查文件是否存在
//     if !path.exists() {
//         return Err(format!("文件不存在: {}", file_path).into());
//     }
    
//     let path_cstr = CString::new(file_path)?;
//     let context_cstr = CString::new(context)?;
    
//     unsafe {
//         let result = setfilecon(path_cstr.as_ptr(), context_cstr.as_ptr());
//         if result < 0 {
//             return Err(format!("无法设置文件 '{}' 的安全上下文为 '{}'", file_path, context).into());
//         }
//     }
    
//     if verbose {
//         println!("已设置 '{}' 的安全上下文为: {}", file_path, context);
//     }
    
//     Ok(())
// }

// /// 递归设置目录及其内容的安全上下文
// fn change_context_recursive(dir_path: &str, context: &str, verbose: bool) -> Result<(), Box<dyn Error>> {
//     let path = Path::new(dir_path);
    
//     // 检查是否为目录
//     if !path.is_dir() {
//         return set_file_context(dir_path, context, verbose);
//     }
    
//     // 设置目录本身的上下文
//     set_file_context(dir_path, context, verbose)?;
    
//     // 递归处理目录内容
//     for entry in fs::read_dir(dir_path)? {
//         let entry = entry?;
//         let entry_path = entry.path();
        
//         if let Some(entry_str) = entry_path.to_str() {
//             if entry_path.is_dir() {
//                 change_context_recursive(entry_str, context, verbose)?;
//             } else {
//                 set_file_context(entry_str, context, verbose)?;
//             }
//         }
//     }
    
//     Ok(())
// }