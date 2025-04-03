pub fn initials(names: Vec<&str>) -> Vec<String> {
    names.iter().map(|&name| {
        let mut initials = String::new();
        let mut chars = name.chars();
        
        // Get first initial
        if let Some(first) = chars.next() {
            if first.is_alphabetic() {
                initials.push(first);
                initials.push('.');
            }
        }
        
        // Get subsequent initials after spaces
        let mut prev_space = false;
        for c in chars {
            if prev_space && c.is_alphabetic() {
                initials.push(' ');
                initials.push(c);
                initials.push('.');
            }
            prev_space = c.is_whitespace();
        }
        
        initials
    }).collect()
}