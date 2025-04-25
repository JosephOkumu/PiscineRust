pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    let n = arr.len();
    if n == 0 {
        return vec![]; // Return empty vector for empty input
    }

    // Initialize result with 1s (for single element, this gives [1])
    let mut result = vec![1; n];

    // Compute products of all elements to the left of each index
    let mut left_product = 1;
    for i in 0..n {
        result[i] = left_product; // For single element, stays 1
        left_product *= arr[i];
    }

    // Compute products of all elements to the right and combine
    let mut right_product = 1;
    for i in (0..n).rev() {
        result[i] *= right_product; // For single element, multiplies by 1
        right_product *= arr[i];
    }

    result
}