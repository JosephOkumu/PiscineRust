pub fn pig_latin(text: &str) -> String {
    let mut result: String = text.to_string();
    if let Some(letter) = result.chars().next() {
        let letter: char = letter.to_ascii_lowercase();
        match letter {
            'a' | 'e' | 'i' | 'o' | 'u' => result += "ay",
            _ if result.chars().nth(1) == Some('q') && result.chars().nth(2) == Some('u') => {
                let mut initial: String = String::new();
                for (index, value) in result.chars().enumerate() {
                    if value == 'u' {
                        initial.push(value);
                        result = result[index+1..].to_string();
                        break
                    }else {
                        initial.push(value)
                    }
                }
                initial.push_str("ay");
                result += &initial
            },
            _ => {
                let mut initial : String = String::new();
                for (index, value) in result.chars().enumerate() {
                    if is_vowel(value) {
                        result = result[index..].to_string();
                        break
                    }else {
                        initial.push(value)
                    }
                }
                initial.push_str("ay");
                result += &initial
            }
        };
    };
    result
}

fn is_vowel(s: char) -> bool {
    match s.to_ascii_lowercase() {
        'a' | 'e' | 'i' | 'o' | 'u' => return true,
        _ => return false,
    }
}