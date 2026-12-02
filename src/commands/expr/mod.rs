// mod.rs
mod args;
pub use args::ExprArgs;
use utilslib::command::Command;
use std::error::Error;
use std::process;

pub struct ExprCommand;

impl Command for ExprCommand {
    type Args = ExprArgs;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> {
        if args.tokens.is_empty() {
            eprintln!("expr: missing expression");
            process::exit(2);
        }

        match evaluate_expression(&args.tokens) {
            Ok(result) => {
                println!("{}", result);
                if result == "0" || result.is_empty() {
                    process::exit(1);
                } else {
                    process::exit(0);
                }
            }
            Err(e) => {
                eprintln!("expr: {}", e);
                process::exit(2);
            }
        }
    }
}

/// 评估表达式
fn evaluate_expression(tokens: &[String]) -> Result<String, Box<dyn Error>> {
    let mut tokens = tokens.to_vec();
    
    // 处理括号表达式（简化版）
    while let Some(start) = find_matching_paren(&tokens) {
        let sub_expr = &tokens[start + 1..tokens.len() - 1];
        let result = evaluate_expression(sub_expr)?;
        tokens.drain(start..tokens.len());
        tokens.insert(start, result);
    }

    // 按优先级处理运算符
    let result = evaluate_with_precedence(&tokens)?;
    Ok(result)
}

/// 按运算符优先级评估表达式
fn evaluate_with_precedence(tokens: &[String]) -> Result<String, Box<dyn Error>> {
    let mut tokens = tokens.to_vec();
    
    // 处理乘除取余
    tokens = evaluate_operations(&tokens, &["*", "/", "%"])?;
    
    // 处理加减
    tokens = evaluate_operations(&tokens, &["+", "-"])?;
    
    // 处理比较运算
    tokens = evaluate_operations(&tokens, &["<", "<=", "=", "!=", ">=", ">"])?;
    
    // 处理逻辑与
    tokens = evaluate_operations(&tokens, &["&"])?;
    
    // 处理逻辑或
    tokens = evaluate_operations(&tokens, &["|"])?;
    
    if tokens.len() != 1 {
        return Err("invalid expression".into());
    }
    
    Ok(tokens[0].clone())
}

/// 处理特定运算符的运算
fn evaluate_operations(tokens: &[String], operators: &[&str]) -> Result<Vec<String>, Box<dyn Error>> {
    let mut result = Vec::new();
    let mut i = 0;
    
    while i < tokens.len() {
        if i + 2 < tokens.len() && operators.contains(&tokens[i + 1].as_str()) {
            let left = &tokens[i];
            let op = &tokens[i + 1];
            let right = &tokens[i + 2];
            
            let value = apply_operator(left, op, right)?;
            result.push(value);
            i += 3;
        } else {
            result.push(tokens[i].clone());
            i += 1;
        }
    }
    
    Ok(result)
}

/// 应用运算符
fn apply_operator(left: &str, op: &str, right: &str) -> Result<String, Box<dyn Error>> {
    match op {
        // 算术运算
        "+" => arithmetic_op(left, right, |a, b| Ok(a + b)),
        "-" => arithmetic_op(left, right, |a, b| Ok(a - b)),
        "*" => arithmetic_op(left, right, |a, b| Ok(a * b)),
        "/" => arithmetic_op(left, right, |a, b| {
            if b == 0 {
                return Err("division by zero".into());
            }
            Ok(a / b)
        }),
        "%" => arithmetic_op(left, right, |a, b| {
            if b == 0 {
                return Err("division by zero".into());
            }
            Ok(a % b)
        }),
        
        // 比较运算
        "<" => compare_op(left, right, |a, b| a < b),
        "<=" => compare_op(left, right, |a, b| a <= b),
        "=" => compare_op(left, right, |a, b| a == b),
        "!=" => compare_op(left, right, |a, b| a != b),
        ">=" => compare_op(left, right, |a, b| a >= b),
        ">" => compare_op(left, right, |a, b| a > b),
        
        // 逻辑运算
        "&" => logical_and(left, right),
        "|" => logical_or(left, right),
        
        _ => Err(format!("unknown operator: {}", op).into()),
    }
}

/// 算术运算
fn arithmetic_op<F>(left: &str, right: &str, op: F) -> Result<String, Box<dyn Error>>
where
    F: Fn(i64, i64) -> Result<i64, Box<dyn Error>>,
{
    let left_num: i64 = left.parse()?;
    let right_num: i64 = right.parse()?;
    let result = op(left_num, right_num)?;
    Ok(result.to_string())
}

/// 比较运算
fn compare_op<F>(left: &str, right: &str, op: F) -> Result<String, Box<dyn Error>>
where
    F: Fn(i64, i64) -> bool,
{
    // 尝试数值比较
    if let (Ok(left_num), Ok(right_num)) = (left.parse::<i64>(), right.parse::<i64>()) {
        return Ok(if op(left_num, right_num) { "1" } else { "0" }.to_string());
    }
    
    // 字符串比较 - 需要不同的比较逻辑
    let _result = match op(0, 0) {
        true => left < right,    // 对于 < 操作
        false => left == right,  // 这里需要更复杂的处理...
    };
    
    // 简化处理：对于非数值比较，只支持相等性比较
    if op(1, 1) { // 检查是否是相等性操作
        Ok(if left == right { "1" } else { "0" }.to_string())
    } else {
        // 对于其他比较操作，尝试数值转换失败后返回错误或默认值
        Err("non-numeric comparison not fully implemented".into())
    }
}

/// 逻辑与
fn logical_and(left: &str, right: &str) -> Result<String, Box<dyn Error>> {
    let left_truthy = is_truthy(left);
    let right_truthy = is_truthy(right);
    
    if left_truthy && right_truthy {
        Ok(left.to_string())
    } else {
        Ok("0".to_string())
    }
}

/// 逻辑或
fn logical_or(left: &str, right: &str) -> Result<String, Box<dyn Error>> {
    if is_truthy(left) {
        Ok(left.to_string())
    } else if is_truthy(right) {
        Ok(right.to_string())
    } else {
        Ok("0".to_string())
    }
}

/// 检查值是否为真（非0且非空）
fn is_truthy(value: &str) -> bool {
    !value.is_empty() && value != "0"
}

/// 查找匹配的括号（简化版）
fn find_matching_paren(tokens: &[String]) -> Option<usize> {
    let mut stack = Vec::new();
    
    for (i, token) in tokens.iter().enumerate() {
        if token == "(" {
            stack.push(i);
        } else if token == ")" {
            if let Some(start) = stack.pop() {
                return Some(start);
            }
        }
    }
    
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arithmetic() {
        assert_eq!(apply_operator("2", "+", "3").unwrap(), "5");
        assert_eq!(apply_operator("5", "-", "3").unwrap(), "2");
        assert_eq!(apply_operator("2", "*", "3").unwrap(), "6");
        assert_eq!(apply_operator("6", "/", "3").unwrap(), "2");
        assert_eq!(apply_operator("7", "%", "3").unwrap(), "1");
    }

    #[test]
    fn test_comparison() {
        assert_eq!(apply_operator("2", "<", "3").unwrap(), "1");
        assert_eq!(apply_operator("3", "<", "2").unwrap(), "0");
        assert_eq!(apply_operator("2", "=", "2").unwrap(), "1");
        assert_eq!(apply_operator("hello", "=", "world").unwrap(), "0");
    }

    #[test]
    fn test_logical() {
        assert_eq!(apply_operator("1", "&", "2").unwrap(), "1");
        assert_eq!(apply_operator("0", "&", "2").unwrap(), "0");
        assert_eq!(apply_operator("0", "|", "2").unwrap(), "2");
        assert_eq!(apply_operator("0", "|", "0").unwrap(), "0");
    }
}

#[cfg(test)]
mod test;