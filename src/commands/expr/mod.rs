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
{ todo!() }

/// 逻辑与
fn logical_and(left: &str, right: &str) -> Result<String, Box<dyn Error>> { todo!() }

/// 逻辑或
fn logical_or(left: &str, right: &str) -> Result<String, Box<dyn Error>> { todo!() }

/// 检查值是否为真（非0且非空）
fn is_truthy(value: &str) -> bool { todo!() }

/// 查找匹配的括号（简化版）
fn find_matching_paren(tokens: &[String]) -> Option<usize> { todo!() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arithmetic() { todo!() }

    #[test]
    fn test_comparison() { todo!() }

    #[test]
    fn test_logical() { todo!() }
}

#[cfg(test)]
mod test;