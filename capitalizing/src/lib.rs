pub fn capitalize_first(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        None => String::new(),
        Some(first_char) => {
            let first_upper = first_char.to_uppercase().collect::<String>();
            first_upper + chars.as_str()
        }
    }
}

pub fn title_case(input: &str) -> String {
    // This handles any whitespace characters properly
    let mut result = String::new();
    let mut capitalize_next = true;
    
    for c in input.chars() {
        if c.is_whitespace() {
            result.push(' ');  // Replace any whitespace with a single space
            capitalize_next = true;
        } else if capitalize_next {
            result.push_str(&c.to_uppercase().collect::<String>());
            capitalize_next = false;
        } else {
            result.push(c);
        }
    }
    
    result
}