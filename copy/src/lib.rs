pub fn first_subword(mut s: String) -> String {
    if s.is_empty() {
        return s;  // Returns empty string for empty input
    }

    // Find the end of the first subword
    let mut end = s.len();  // Default to full string length
    let chars: Vec<char> = s.chars().collect();  // Convert to Vec<char> for indexing
    
    for (i, &c) in chars.iter().enumerate() {
        if i > 0 {  // Skip first character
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
    
    s  // Return the modified string
}