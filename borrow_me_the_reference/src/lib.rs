pub fn delete_and_backspace(s: &mut String) {
    let mut result = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    
    while i < chars.len() {
        match chars[i] {
            '-' => {
                // Backspace: remove the previous character if one exists
                if !result.is_empty() {
                    result.pop();
                }
            },
            '+' => {
                // Delete: skip the next character if one exists
                i += 1;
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
    
    // Replace the original string content with our processed result
    s.clear();
    s.push_str(&result);
}

pub fn do_operations(v: &mut [String]) {
    for string in v.iter_mut() {
        // Find the operator position
        let op_pos = string.find(|c| c == '+' || c == '-');
        
        if let Some(pos) = op_pos {
            // Split the string at the operator position
            let operator = string.chars().nth(pos).unwrap();
            let left = &string[..pos];
            let right = &string[pos+1..];
            
            // Parse the operands
            let left_num: i32 = left.parse().unwrap_or(0);
            let right_num: i32 = right.parse().unwrap_or(0);
            
            // Perform the operation
            let result = match operator {
                '+' => left_num + right_num,
                '-' => left_num - right_num,
                _ => 0, // Shouldn't happen given our check above
            };
            
            // Replace the string with the result
            string.clear();
            string.push_str(&result.to_string());
        }
    }
}