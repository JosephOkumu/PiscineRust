pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    let n = arr.len();
    if n == 0 {
        return vec![];
    }

    // Initialize output vector
    let mut result = vec![1; n];

    // Compute products of all elements to the left of each index
    let mut left_product = 1;
    for i in 0..n {
        result[i] = left_product;
        left_product *= arr[i];
    }

    // Compute products of all elements to the right and combine with left products
    let mut right_product = 1;
    for i in (0..n).rev() {
        result[i] *= right_product;
        right_product *= arr[i];
    }

    result
}