pub fn nbr_function(n: i32) -> (i32, f64, f64) {
    let exp = (n as f64).exp();
    let ln = if n == 0 {
        std::f64::NEG_INFINITY
    } else {
        (n.abs() as f64).ln()
    };
    (n, exp, ln)
}

pub fn vec_function(v: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let exp_vec: Vec<f64> = v.iter().map(|&x| (x as f64).exp()).collect();
    (v, exp_vec)
}

pub fn str_function(s: String) -> (String, String) {
    let numbers: Vec<i32> = s
        .split_whitespace()
        .filter_map(|x| x.parse::<i32>().ok())
        .collect();
    
    let exp_str = numbers
        .iter()
        .map(|&x| (x as f64).exp().to_string())
        .collect::<Vec<String>>()
        .join(" ");
    
    (s, exp_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_functions() {
        // Test nbr_function
        assert_eq!(nbr_function(1), (1, 2.718281828459045, 0.0));
        assert_eq!(nbr_function(0), (0, 1.0, std::f64::NEG_INFINITY));
        assert_eq!(nbr_function(-1), (-1, 0.36787944117144233, 0.0));

        // Test vec_function
        assert_eq!(
            vec_function(vec![1, 2, 4]),
            (
                vec![1, 2, 4],
                vec![2.718281828459045, 7.38905609893065, 54.598150033144236]
            )
        );
        assert_eq!(
            vec_function(vec![0, 1]),
            (vec![0, 1], vec![1.0, 2.718281828459045])
        );
        assert_eq!(
            vec_function(vec![1, 2, 4, 5]),
            (
                vec![1, 2, 4, 5],
                vec![
                    2.718281828459045,
                    7.38905609893065,
                    54.598150033144236,
                    148.4131591025766
                ]
            )
        );

        // Test str_function
        assert_eq!(
            str_function(String::from("1 2 4")),
            (
                "1 2 4".to_string(),
                "2.718281828459045 7.38905609893065 54.598150033144236".to_string()
            )
        );
        assert_eq!(
            str_function(String::from("1 0")),
            (
                "1 0".to_string(),
                "2.718281828459045 1".to_string()
            )
        );
        assert_eq!(
            str_function(String::from("1 2 4 5 6")),
            (
                "1 2 4 5 6".to_string(),
                "2.718281828459045 7.38905609893065 54.598150033144236 148.4131591025766 403.4287934927351".to_string()
            )
        );
    }
}