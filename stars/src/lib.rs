pub fn stars(n: u32) -> String {
    let count = 1 << n; // 2^n using left shift
    "*".repeat(count as usize)
}