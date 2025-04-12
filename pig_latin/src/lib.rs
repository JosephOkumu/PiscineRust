pub fn pig_latin(text: &str) -> String {
    // Empty string case
    if text.is_empty() {
        return String::new();
    }

    // Helper function to check if a character is a vowel
    fn is_vowel(c: char) -> bool {
        matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u')
    }

    // Get the first character
    let first_char = text.chars().next().unwrap();
    
    // Case 1: Word begins with a vowel
    if is_vowel(first_char) {
        return format!("{}ay", text);
    }
    
    // Convert to chars for easier processing
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    
    // Find the position of the first vowel
    let mut first_vowel_pos = 0;
    for i in 0..len {
        if is_vowel(chars[i]) {
            // Handle the special case of 'qu'
            if i > 0 && chars[i-1] == 'q' && chars[i] == 'u' {
                continue;
            }
            first_vowel_pos = i;
            break;
        }
    }
    
    // If no vowel is found, move the entire word and add 'ay'
    if first_vowel_pos == 0 {
        return format!("{}ay", text);
    }
    
    // Build the resulting string
    let mut result = String::new();
    
    // Add the part of the word starting from the first vowel
    for i in first_vowel_pos..len {
        result.push(chars[i]);
    }
    
    // Add the consonants that were at the beginning
    for i in 0..first_vowel_pos {
        result.push(chars[i]);
    }
    
    // Add 'ay' at the end
    result.push_str("ay");
    
    result
}