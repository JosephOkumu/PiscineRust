use std::char;

pub fn delete_and_backspace(s: &mut String) {
    //"bpp--o+er+++sskroi-++lcw"
    let mut i = 0;
    while i < s.len() {
        if s.chars().nth(i).unwrap() == '-' {
            s.remove(i); // remove the '-'
            if i > 0 {
                // if not the first fchar
                s.remove(i - 1); // remove the char before the '-'
                i -= 1; // go back one char because we removed one char from the string (the char before the '-')
            }
        } else {
            i += 1;
        }
    }
    let check_string = s.replace('+', "");
    if check_string.len() == 0 {
        *s = "".to_string();
        return;
    }

    // "bo+er+++sskro++lcw"
    let mut i = s.len() - 1;
    while i > 0 {
        if s.chars().nth(i).unwrap() == '+' {
            if i + 1 < s.len() {
                s.remove(i); // remove the '+'
                s.remove(i); // remove the char after the '+'
            }
        } else {
            i -= 1;
            // This will handle the case where the first char is a '+'
            if i == 0 && s.chars().nth(i).unwrap() == '+' {
                s.remove(i);
                s.remove(i);
            }
        }
    }
    // "borrow"
}

// ["2+2", "3+2", "10-3", "5+5"] -> ["4", "5", "7", "10"]
pub fn do_operations(s: &mut Vec<String>) {
    /*
    - create a helper function that takes a string literal of form "x+y" or "x-y" and returns the result of the operation as a string
    - iterate over the vector and replace each string literal with the result of the operation
     */
    for i in 0..s.len() {
        s[i] = parse_string(s[i].clone());
    }
}

// parse and evaluate simple arimethic expressions represented as strings
fn parse_string(s: String) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut op = ' ';
    let mut numbers = Vec::new();
    let mut current_number = String::new();

    for c in chars {
        match c {
            '+' | '-' | '*' | '/' => {
                op = c;
                numbers.push(current_number.parse::<i32>().unwrap());
                current_number = String::new();
            }
            _ => current_number.push(c),
        }
    }
    current_number.parse::<i32>().unwrap();
    numbers.push(current_number.parse::<i32>().unwrap());

    let a = numbers[0];
    let b = numbers[1];

    match op {
        '+' => (a + b).to_string(),
        '-' => (a - b).to_string(),
        '*' => (a * b).to_string(),
        '/' => (a / b).to_string(),
        _ => panic!("Can't do the expression"),
    }
}