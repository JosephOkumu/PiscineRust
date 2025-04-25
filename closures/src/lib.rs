// src/lib.rs

/// Returns a vector containing the squares of the first 50 even numbers.
///
/// Uses closures and iterators to generate the sequence: [4, 16, 36, ..., 10000].
///
/// # Examples
///
/// ```
/// let result = closures::first_fifty_even_square();
/// assert_eq!(result.len(), 50);
/// assert_eq!(result[0], 4);
/// assert_eq!(result[49], 10000);
/// ```
pub fn first_fifty_even_square() -> Vec<i32> {
    (1..) // Infinite range starting from 1
        .map(|x| x * 2) // Generate even numbers: 2, 4, 6, ...
        .map(|x| x * x) // Square each number: 4, 16, 36, ...
        .take(50) // Take the first 50 elements
        .collect() // Collect into a Vec<i32>
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_fifty_even_square() {
        let result = first_fifty_even_square();
        assert_eq!(result.len(), 50);
        assert_eq!(result[0], 4); // First element: 2^2
        assert_eq!(result[1], 16); // Second element: 4^2
        assert_eq!(result[2], 36); // Third element: 6^2
        assert_eq!(result[49], 10000); // Last element: 100^2
    }
}