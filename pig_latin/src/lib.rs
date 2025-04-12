pub fn pig_latin(text: &str) -> String {
    let vowels = ['a', 'e', 'i', 'o', 'u'];

    // Handle empty string
    if text.is_empty() {
        return String::new();
    }

    let chars: Vec<char> = text.chars().collect();
    let first_char = chars[0].to_ascii_lowercase();

    // Rule 1: Word starts with a vowel
    if vowels.contains(&first_char) {
        return format!("{}ay", text);
    }

    // Rule 2: Check for consonant followed by "qu"
    if text.len() >= 3 && chars[1].to_ascii_lowercase() == 'q' && chars[2].to_ascii_lowercase() == 'u' {
        return format!("{}{}ay", &text[3..], &text[..3]);
    }
    // Check for "qu" at start
    if text.len() >= 2 && chars[0].to_ascii_lowercase() == 'q' && chars[1].to_ascii_lowercase() == 'u' {
        return format!("{}{}ay", &text[2..], &text[..2]);
    }

    // Rule 3: Consonant-starting word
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
        None => format!("{}ay", text), // No vowels, just add "ay"
    }
}