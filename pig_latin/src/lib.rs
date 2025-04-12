pub fn pig_latin(text: &str) -> String {
    // Empty string case
    if text.is_empty() {
        return String::new();
    }

    // Helper function to check if a character is a vowel
    fn is_vowel(c: char) -> bool {
        matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u')
    }

    // Convert to chars for easier processing
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    
    // Case 1: Word begins with a vowel
    if len > 0 && is_vowel(chars[0]) {
        return format!("{}ay", text);
    }
    
    // Build the result
    let mut result = String::new();
    
    // Special case for words starting with "qu"
    if len >= 2 && chars[0] == 'q' && chars[1] == 'u' {
        for i in 2..len {
            result.push(chars[i]);
        }
        result.push_str("quay");
        return result;
    }
    
    // Handle the case where a consonant is followed by "qu"
    if len >= 3 && !is_vowel(chars[0]) && chars[1] == 'q' && chars[2] == 'u' {
        // Start with the "qu"
        result.push('q');
        result.push('u');
        
        // Add the rest of the word after "qu"
        for i in 3..len {
            result.push(chars[i]);
        }
        
        // Add the first consonant and "ay"
        result.push(chars[0]);
        result.push_str("ay");
        
        return result;
    }
    
    // Standard consonant case: find the first vowel
    let mut first_vowel_pos = len; // Default to end of string if no vowel found
    for i in 0..len {
        if is_vowel(chars[i]) {
            first_vowel_pos = i;
            break;
        }
    }
    
    // If no vowel is found, move the entire word and add 'ay'
    if first_vowel_pos == len {
        return format!("{}ay", text);
    }
    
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