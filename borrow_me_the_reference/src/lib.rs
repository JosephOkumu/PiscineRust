pub fn delete_and_backspace(s: &mut String) {
    let mut i = 0;
    
    // We need to manipulate the string character by character
    // Using a vector of chars for easier manipulation
    let mut chars: Vec<char> = s.chars().collect();
    
    // Process the string with backspace and delete operations
    while i < chars.len() {
        match chars[i] {
            '-' => {
                // Backspace: remove current '-' and the character before it
                chars.remove(i); // Remove the '-'
                if i > 0 {
                    chars.remove(i-1); // Remove the character before '-'
                    i -= 1; // Move index back one position
                }
            },
            '+' => {
                // Delete: remove current '+' and the character after it
                chars.remove(i); // Remove the '+'
                if i < chars.len() {
                    chars.remove(i); // Remove the character after '+'
                }
                // Don't increment i since we removed two characters
            },
            _ => {
                // Regular character: just move to next position
                i += 1;
            }
        }
    }
    
    // Convert the vector back to a string and replace the original
    *s = chars.into_iter().collect();
}

pub fn do_operations(v: &mut [String]) {
    for string in v.iter_mut() {
        if let Some(index) = string.find(|c| c == '+' || c == '-') {
            let operator = string.chars().nth(index).unwrap();
            let left = &string[..index];
            let right = &string[index+1..];
            
            let left_num: i32 = left.parse().unwrap();
            let right_num: i32 = right.parse().unwrap();
            
            let result = match operator {
                '+' => left_num + right_num,
                '-' => left_num - right_num,
                _ => unreachable!(),
            };
            
            *string = result.to_string();
        }
    }
}