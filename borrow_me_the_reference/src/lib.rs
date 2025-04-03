pub fn delete_and_backspace(s: &mut String) {
    let mut result = String::new();
    let mut i = 0;
    let chars: Vec<char> = s.chars().collect();
    
    while i < chars.len() {
        match chars[i] {
            '-' => {
                // Backspace: remove the last character from result
                result.pop();
            },
            '+' => {
                // Delete: skip the next character
                i += 1;
                // Check bounds to avoid index out of bounds
                if i >= chars.len() {
                    break;
                }
            },
            c => {
                // Regular character: add to result
                result.push(c);
            }
        }
        i += 1;
    }
    
    *s = result;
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