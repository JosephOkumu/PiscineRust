pub fn pig_latin(text: &str) -> String {
    let vowels = ['a', 'e', 'i', 'o', 'u'];
    
    // Handle empty string
    if text.is_empty() {
        return String::new();
    }

    let mut chars: Vec<char> = text.chars().collect();
    let first_char = chars[0].to_ascii_lowercase();
    
    // Check if word starts with a vowel
    if vowels.contains(&first_char) {
        return format!("{}ay", text);
    }
    
    // Check for "qu" case
    if text.len() >= 2 && chars[0].to_ascii_lowercase() != 'q' && chars[1].to_ascii_lowercase() == 'u' {
        return format!("{}{}ay", &text[2..], &text[..2]);
    }
    
    // Handle consonant case
    let mut vowel_index = None;
    for (i, c) in chars.iter().enumerate() {
        if vowels.contains(&c.to_ascii_lowercase()) {
            vowel_index = Some(i);
            break;
        }
    }
    
    match vowel_index {
        Some(i) => {
            let (start, rest) = text.split_at(i);
            format!("{}{}ay", rest, start)
        }
        None => format!("{}ay", text) // No vowels found, just add "ay"
    }
}