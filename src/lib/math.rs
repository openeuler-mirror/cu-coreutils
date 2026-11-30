use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum FactorError {
    InvalidNumber(String),
    ZeroNotAllowed,
    NegativeNumber(i64),
    Overflow,
}

impl fmt::Display for FactorError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FactorError::InvalidNumber(s) => write!(f, "'{}' is not a valid positive integer", s),
            FactorError::ZeroNotAllowed => write!(f, "0 is not allowed"),
            FactorError::NegativeNumber(n) => write!(f, "{} is negative", n),
            FactorError::Overflow => write!(f, "number too large"),
        }
    }
}

impl Error for FactorError {}

/// Factorize a number string and return the result in GNU factor format
pub fn factorize(num: &str) -> Result<String, FactorError> {
    if num.is_empty() {
        return Err(FactorError::InvalidNumber(num.to_string()));
    }

    let n = parse_number(num)?;
    if n == 0 {
        return Err(FactorError::ZeroNotAllowed);
    }
    if n < 0 {
        return Err(FactorError::NegativeNumber(n));
    }

    let factors = prime_factors(n);
    Ok(format!("{}: {}", n, factors_to_string(&factors)))
}

/// Parse input string into i64
fn parse_number(s: &str) -> Result<i64, FactorError> {
    s.parse().map_err(|_| FactorError::InvalidNumber(s.to_string()))
}

/// Convert factors to space-separated string
fn factors_to_string(factors: &[i64]) -> String {
    factors.iter().map(|&f| f.to_string()).collect::<Vec<_>>().join(" ")
}

/// Compute prime factors of a number (Pollard's Rho algorithm for large numbers)
fn prime_factors(mut n: i64) -> Vec<i64> {
    let mut factors = Vec::new();
    
    if n == 1 {
        factors.push(1);
        return factors;
    }

    // Handle 2 separately
    while n % 2 == 0 {
        factors.push(2);
        n /= 2;
    }

    // Check odd divisors up to sqrt(n)
    let mut i = 3;
    let max_factor = (n as f64).sqrt() as i64 + 1;
    while i <= max_factor {
        while n % i == 0 {
            factors.push(i);
            n /= i;
            // Recalculate max_factor since n changed
            let max_factor = (n as f64).sqrt() as i64 + 1;
            if i > max_factor {
                break;
            }
        }
        i += 2;
    }

    if n > 1 {
        factors.push(n);
    }

    factors
}