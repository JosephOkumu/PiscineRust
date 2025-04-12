pub fn rotate(input: &str, key: i8) -> String {
    let mut result = String::new();
    let key = key % 26; // Normalize the key to handle wrapping around the alphabet

    for c in input.chars() {
        if c.is_ascii_alphabetic() {
            let base = if c.is_ascii_lowercase() { b'a' } else { b'A' } as i8;
            let original_pos = c as i8 - base;
            let new_pos = (original_pos + key + 26) % 26;
            let rotated_char = (base + new_pos) as u8 as char;
            result.push(rotated_char);
        } else {
            result.push(c);
        }
    }
    result
}