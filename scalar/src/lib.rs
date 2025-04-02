// Sum function for 0-255 range
pub fn sum(a: u8, b: u8) -> u8 {
    a.checked_add(b).expect("ERROR: attempt to add with overflow")
}

// Difference function for -32768 to 32767 range
pub fn diff(a: i16, b: i16) -> i16 {
    a.checked_sub(b).expect("ERROR: attempt to subtract with overflow")
}

// Product function for -128 to 127 range
pub fn pro(a: i8, b: i8) -> i8 {
    a.checked_mul(b).expect("ERROR: attempt to multiply with overflow")
}

// Quotient function for 32-bit float values
pub fn quo(a: f32, b: f32) -> f32 {
    a / b
}

// Remainder function for 32-bit float values
pub fn rem(a: f32, b: f32) -> f32 {
    a % b
}

// The original add function that came with the template
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn test_sum() {
        assert_eq!(sum(234, 2), 236);
        // This would panic: sum(1, 255)
    }

    #[test]
    fn test_diff() {
        assert_eq!(diff(234, 2), 232);
        // This would panic: diff(-32768, 32766)
    }

    #[test]
    fn test_pro() {
        assert_eq!(pro(23, 2), 46);
        // This would panic: pro(-128, 2)
    }

    #[test]
    fn test_quo() {
        assert_eq!(quo(22.0, 2.0), 11.0);
        assert_eq!(quo(-128.23, 2.0), -64.115);
    }

    #[test]
    fn test_rem() {
        assert_eq!(rem(22.0, 2.0), 0.0);
        assert!((rem(-128.23, 2.0) - -0.23).abs() < 0.01); // Using approximate comparison for floats
    }
}