// src/lib/fs/text_utils.rs
use std::io::{BufRead, Write};

/// 文本处理配置
#[derive(Debug, Clone)]
pub struct TextProcessingConfig {
    pub max_width: usize,
    pub tab_size: usize,
    pub tabs: Vec<usize>,
    pub break_words: bool,
    pub preserve_spaces: bool,
    pub initial_only: bool,
    // fmt 特定配置
    pub crown_margin: bool,
    pub tagged_paragraph: bool,
    pub uniform_spacing: bool,
    pub split_only: bool,
}

impl Default for TextProcessingConfig {
    fn default() -> Self {
        Self {
            max_width: 80,
            tab_size: 8,
            tabs: vec![8],
            break_words: false,
            preserve_spaces: false,
            initial_only: false,
            crown_margin: false,
            tagged_paragraph: false,
            uniform_spacing: false,
            split_only: false,
        }
    }
}


/// 处理输入文本并应用格式化
pub fn process_text<R, W>(
    mut input: R,
    output: &mut W,
    config: &TextProcessingConfig,
    processor: fn(&str, &TextProcessingConfig, &mut String) -> String,
) -> Result<(), std::io::Error>
where
    R: BufRead,
    W: Write,
{
    let mut line = String::new();
    
    while input.read_line(&mut line)? > 0 {
        let processed = processor(&line, config, &mut String::new());
        write!(output, "{}", processed)?;
        line.clear();
    }
    
    Ok(())
}

/// 基础的行折叠功能（用于 fold 命令）
pub fn fold_line(line: &str, config: &TextProcessingConfig, _buffer: &mut String) -> String {
    let mut result = String::new();
    let mut current_pos = 0;
    let mut chars = line.chars().peekable();
    let mut pending_char: Option<char> = None;
    
    while pending_char.is_some() || chars.peek().is_some() {
        let c = if let Some(pc) = pending_char.take() {
            pc
        } else {
            chars.next().unwrap()
        };
        let char_width = if c == '\t' {
            config.tab_size - (current_pos % config.tab_size)
        } else {
            1
        };
        
        if current_pos + char_width > config.max_width && current_pos > 0 {
            result.push('\n');
            current_pos = 0;
            pending_char = Some(c);
            continue;
        }
        
        result.push(c);
        current_pos += char_width;
    }
    
    result
}

/// 制表符扩展功能（用于 expand 命令）
pub fn expand_tabs(line: &str, config: &TextProcessingConfig, buffer: &mut String) -> String {
    buffer.clear();
    let mut column = 0;
    let mut in_initial = true;
    
    for c in line.chars() {
        if c == '\t' {
            if !config.initial_only || in_initial {
                let spaces_needed = if config.tabs.len() == 1 {
                    // 单一制表位
                    config.tab_size - (column % config.tab_size)
                } else {
                    // 多制表位
                    let next_tab_stop = config.tabs.iter()
                        .find(|&&stop| stop > column)
                        .copied()
                        .unwrap_or(column + 1);
                    next_tab_stop - column
                };
                
                buffer.push_str(&" ".repeat(spaces_needed));
                column += spaces_needed;
            } else {
                buffer.push(c);
                column += 1;
            }
        } else {
            buffer.push(c);
            column += 1;
            if !c.is_whitespace() {
                in_initial = false;
            }
        }
    }
    
    buffer.clone()
}

/// 文本格式化功能（用于 fmt 命令）
pub fn format_paragraph(
    words: &[String],
    config: &TextProcessingConfig,
    first_line_indent: usize,
    second_line_indent: usize,
    buffer: &mut String,
) -> String {
    buffer.clear();
    let mut current_line = String::new();
    let mut current_width = 0;
    let mut is_first_line = true;

    for word in words {
        if word == " " {
            // 空格处理
            if current_width > 0 && !current_line.ends_with(' ') {
                current_line.push(' ');
                current_width += 1;
            }
            continue;
        }

        // 确定当前行的缩进
        let indent = if is_first_line {
            if config.tagged_paragraph {
                second_line_indent
            } else if config.crown_margin {
                first_line_indent
            } else {
                0
            }
        } else if config.crown_margin || config.tagged_paragraph {
            second_line_indent
        } else {
            0
        };

        let potential_width = if current_width == 0 {
            indent + word.len()
        } else {
            current_width + 1 + word.len()
        };

        if potential_width > config.max_width && current_width > 0 {
            // 换行
            buffer.push_str(current_line.trim_end());
            buffer.push('\n');
            current_line.clear();
            current_width = 0;
            is_first_line = false;
        }

        if current_width == 0 {
            // 行首添加缩进
            current_line.push_str(&" ".repeat(indent));
            current_width = indent;
        } else if !current_line.ends_with(' ') {
            current_line.push(' ');
            current_width += 1;
        }

        current_line.push_str(word);
        current_width += word.len();
    }

    // 添加最后一行
    if !current_line.is_empty() {
        buffer.push_str(current_line.trim_end());
    }

    buffer.clone()
}

// 添加计算缩进的辅助函数
pub fn calculate_indent(line: &str) -> usize {
    line.chars()
        .take_while(|c| c.is_whitespace())
        .count()
}


/// 计算字符串的显示宽度（考虑制表符）
pub fn visual_width(s: &str, tab_size: usize) -> usize {
    let mut width = 0;
    for c in s.chars() {
        if c == '\t' {
            width += tab_size - (width % tab_size);
        } else {
            width += 1;
        }
    }
    width
}

/// 在指定位置折断字符串
pub fn break_string(s: &str, max_width: usize, tab_size: usize) -> (String, String) {
    let mut current_width = 0;
    let mut break_index = 0;
    
    for (i, c) in s.char_indices() {
        let char_width = if c == '\t' {
            tab_size - (current_width % tab_size)
        } else {
            1
        };
        
        if current_width + char_width > max_width {
            break;
        }
        
        current_width += char_width;
        break_index = i + c.len_utf8();
    }
    
    let (first, remainder) = s.split_at(break_index);
    (first.to_string(), remainder.to_string())
}

/// 处理多字节字符安全的子字符串截取
pub fn safe_substring(s: &str, start: usize, max_chars: usize) -> String {
    s.chars()
        .skip(start)
        .take(max_chars)
        .collect()
}

/// 检查是否可以在指定位置折断单词
pub fn can_break_at(s: &str, pos: usize) -> bool {
    if pos == 0 || pos >= s.len() {
        return false;
    }
    
    let prev_char = s.chars().nth(pos - 1);
    let next_char = s.chars().nth(pos);
    
    match (prev_char, next_char) {
        (Some(p), Some(n)) => {
            // 在空格处可以折断
            p.is_whitespace() || n.is_whitespace() ||
            // 或者在标点符号后
            (p.is_ascii_punctuation() && !n.is_whitespace())
        }
        _ => false,
    }
}

/// 快速制表符扩展（用于测试）
pub fn expand_tabs_quick(line: &str, tab_size: usize) -> String {
    let config = TextProcessingConfig {
        tab_size,
        tabs: vec![tab_size],
        ..TextProcessingConfig::default()
    };
    let mut buffer = String::new();
    expand_tabs(line, &config, &mut buffer)
}

pub fn split_preserve_spaces(line: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current_word = String::new();
    let mut in_word = false;
    let mut last_was_space = false;

    for c in line.chars() {
        if c.is_whitespace() {
            if in_word {
                result.push(current_word.clone());
                current_word.clear();
                in_word = false;
            }
            if !last_was_space {
                result.push(" ".to_string());
                last_was_space = true;
            }
        } else {
            current_word.push(c);
            in_word = true;
            last_was_space = false;
        }
    }

    if in_word {
        result.push(current_word);
    }

    result
}

/// 快速格式化段落的便捷函数
pub fn format_paragraph_quick(
    text: &str,
    max_width: usize,
    buffer: &mut String,
) -> String {
    let config = TextProcessingConfig {
        max_width,
        ..TextProcessingConfig::default()
    };
    let words = split_preserve_spaces(text);
    format_paragraph(&words, &config, 0, 0, buffer)
}