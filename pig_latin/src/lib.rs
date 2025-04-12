pub fn pig_latin(text: &str) -> String {
    let vowels = ['a', 'e', 'i', 'o', 'u'];
    let mut chars = text.chars().peekable();
    let mut consonant_cluster = String::new();

    // Check if the word starts with a vowel
    if let Some(&first_char) = chars.peek() {
        if vowels.contains(&first_char.to_ascii_lowercase()) {
            return format!("{}ay", text);
        }
    }

    // Collect the consonant cluster
    while let Some(&c) = chars.peek() {
        let lower_c = c.to_ascii_lowercase();
        if vowels.contains(&lower_c) {
            break;
        }
        consonant_cluster.push(chars.next().unwrap());
        // Check for "qu" case
        if consonant_cluster.ends_with('q') || consonant_cluster.ends_with('Q') {
            if let Some(&next_char) = chars.peek() {
                if next_char.to_ascii_lowercase() == 'u' {
                    consonant_cluster.push(chars.next().unwrap());
                }
            }
        }
    }

    // The rest of the word after the consonant cluster
    let rest_of_word: String = chars.collect();

    format!("{}{}ay", rest_of_word, consonant_cluster)
}