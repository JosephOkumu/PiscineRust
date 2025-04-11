pub fn talking(text: &str) -> &str {
    if text.is_empty() {
        return "Just say something!";
    }
    
    let is_yelling = text.chars().all(|c| !c.is_alphabetic() || c.is_uppercase());
    let is_question = text.trim().ends_with('?');
    
    match (is_yelling, is_question) {
        (true, true) => "Quiet, I am thinking!",
        (true, false) => "There is no need to yell, calm down!",
        (false, true) => "Sure.",
        _ => "Interesting",
    }
}