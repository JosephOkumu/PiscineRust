pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    // Original value, exponential function, natural logarithm of absolute value
    let exp = (c as f64).exp();
    let ln = if c != 0 {
        (c.abs() as f64).ln()
    } else {
        f64::NEG_INFINITY // Natural log of 0 is negative infinity
    };
    
    (c, exp, ln)
}

pub fn str_function(a: String) -> (String, String) {
    // Original string and exponential function of each number
    let numbers: Vec<f64> = a
        .split_whitespace()
        .filter_map(|s| s.parse::<f64>().ok())
        .collect();
    
    let exp_results: Vec<String> = numbers
        .iter()
        .map(|&num| num.exp().to_string())
        .collect();
    
    (a, exp_results.join(" "))
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    // Original vector and natural logarithm of each absolute value
    let ln_results: Vec<f64> = b
        .iter()
        .map(|&num| (num.abs() as f64).ln())
        .collect();
    
    (b, ln_results)
}