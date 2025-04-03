pub fn first_subword(mut s: String) -> String {
    if s.is_empty() {
        return s;
    }

    // Find the end of the first subword
    let mut end = s.len();
    let chars: Vec<char> = s.chars().collect();
    
    for (i, &c) in chars.iter().enumerate() {
        if i > 0 {
            // Check for snake_case (underscore)
            if c == '_' {
                end = i;
                break;
            }
            // Check for camelCase/PascalCase (uppercase after lowercase)
            if c.is_uppercase() && chars[i-1].is_lowercase() {
                end = i;
                break;
            }
        }
    }

    // If we found a boundary, truncate the string
    if end < s.len() {
        s.truncate(end);
    }
    
    s
}