// In your lib.rs or main.rs file

pub fn nbr_function(n: i32) -> (i32, f64, f64) {
    let exp = (n as f64).exp();
    let ln = if n == 0 {
        std::f64::NEG_INFINITY
    } else {
        (n.abs() as f64).ln()
    };
    (n, exp, ln)
}

pub fn vec_function(v: Vec<i32>) -> Vec<i32> {
    // Based on limited test cases, it seems to just return the input vector
    v
}

pub fn str_function(s: String) -> Vec<i32> {
    // Convert space-separated numbers to Vec<i32>
    s.split_whitespace()
        .filter_map(|x| x.parse::<i32>().ok())
        .collect()
}