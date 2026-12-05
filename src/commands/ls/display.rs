use std::path::Path;
use std::io::{self, Write};
use utilslib::fs::metadata::FileMetadata;
use std::os::unix::fs::{FileTypeExt, PermissionsExt}; 
use std::os::linux::fs::MetadataExt; // Linux系统上使用正确的MetadataExt导入以获取实际磁盘块数
use utilslib::fs::utils;
use super::args::{LsArgs, ColorMode};

use std::collections::HashMap;
use std::env;

// 定义列宽度结构体
pub struct ColumnWidths {
    nlink_width: usize,
    owner_width: usize,
    group_width: usize,
    size_width: usize,
}

/// 获取终端列数
fn get_terminal_columns() -> Result<usize, Box<dyn std::error::Error>> {
    unsafe {
        let mut winsize: libc::winsize = std::mem::zeroed();
        let rc = libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut winsize);
        if rc == 0 && winsize.ws_col > 0 {
            Ok(winsize.ws_col as usize)
        } else {
            // 如果无法获取终端宽度，返回默认值
            Ok(80)
        }
    }
}

/// 计算字符串的显示宽度（不考虑颜色代码）
fn string_display_width(s: &str) -> usize {
    // 移除ANSI颜色代码后计算长度
    let mut width = 0;
    let mut in_escape = false;
    
    for c in s.chars() {
        if c == '\x1b' {
            in_escape = true;
        } else if in_escape {
            if c == 'm' {
                in_escape = false;
            }
        } else {
            width += 1;
        }
    }
    
    width
}

/// 多列格式化显示文件列表
pub fn display_entries_in_columns(
    entries: &[std::fs::DirEntry], 
    args: &LsArgs
) -> Result<(), Box<dyn std::error::Error>> { todo!() }

/// 计算适合当前终端宽度的列数
fn calculate_columns(terminal_width: usize, item_widths: &[usize], item_count: usize) -> usize { todo!() }

/// 计算每列的最大显示宽度
fn calculate_column_widths(items: &[String], columns: usize, rows: usize) -> Vec<usize> { todo!() }

// 预计算所有条目的元数据和最大列宽度
pub fn calculate_long_format_widths(entries: &[std::fs::DirEntry], args: &LsArgs) -> Result<ColumnWidths, Box<dyn std::error::Error>> { todo!() }

pub fn display_entry(path: &Path, args: &LsArgs, _is_last: bool, column_widths: Option<&ColumnWidths>) -> Result<(), Box<dyn std::error::Error>> { todo!() }

fn display_long_format(path: &Path, args: &LsArgs, column_widths: Option<&ColumnWidths>) -> Result<(), Box<dyn std::error::Error>> { todo!() }

pub fn sort_entries(entries: &mut [std::fs::DirEntry], args: &LsArgs) { todo!() }

/// 解析LS_COLORS环境变量
fn parse_ls_colors() -> HashMap<String, String> { todo!() }

/// 检查终端是否支持颜色
fn is_terminal_supports_color() -> bool { todo!() }

/// 根据文件类型和颜色设置获取带颜色的文件名
fn get_colored_filename(path: &Path, args: &LsArgs) -> Result<String, Box<dyn std::error::Error>> { todo!() }