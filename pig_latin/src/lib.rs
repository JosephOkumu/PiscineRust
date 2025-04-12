pub fn pig_latin(text: &str) -> String {
    let vowels = ['a', 'e', 'i', 'o', 'u'];
    let mut chars = text.chars().collect::<Vec<_>>();
    let mut consonant_cluster = Vec::new();
    let mut i = 0;
    
    while i < chars.len() {
        let c = chars[i].to_ascii_lowercase();
        if vowels.contains(&c) {
            break;
        }
        consonant_cluster.push(chars[i]);
        i += 1;
        // Check for "qu" case
        if i < chars.len() && c == 'q' && chars[i].to_ascii_lowercase() == 'u' {
            consonant_cluster.push(chars[i]);
            i += 1;
        }
    }
    
    if consonant_cluster.is_empty() {
        format!("{}ay", text)
    } else {
        let rest = &text[i..];
        format!("{}{}ay", rest, consonant_cluster.iter().collect::<String>())
    }
}