pub fn number_logic(num: u32) -> bool {
    let mut temp = num;
    let mut digits = Vec::new();
    
    if temp == 0 {
        digits.push(0);
    } else {
        while temp > 0 {
            digits.push(temp % 10);
            temp /= 10;
        }
    }
    
    let digits_count = digits.len() as u32;
    let sum: u32 = digits.iter().map(|&d| d.pow(digits_count)).sum();
    
    sum == num
}