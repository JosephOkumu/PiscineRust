fn scytale_cipher(message: String, i: u32) -> String {
    let length = message.len();
    let rows = (length + i as usize - 1) / i as usize; // Calculate number of rows (ceiling division)
    let mut result = String::with_capacity(length);
    
    // Read by columns
    for col in 0..i as usize {
        for row in 0..rows {
            let index = row * i as usize + col;
            if index < length {
                result.push(message.chars().nth(index).unwrap());
            }
        }
    }
    
    result
}