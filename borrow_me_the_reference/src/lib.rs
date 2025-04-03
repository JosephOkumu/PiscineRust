pub fn delete_and_backspace(s: &mut String) {
    // The string we'll build as we process each character
    let mut result = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    
    while i < chars.len() {
        match chars[i] {
            '-' => {
                // Backspace: remove the last character from result
                result.pop();
            },
            '+' => {
                // Delete: skip over the next character in the input string
                i += 1;
            },
            c => {
                // Normal character: add to result
                result.push(c);
            }
        }
        i += 1;
    }
    
    // Replace the original string with our processed result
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