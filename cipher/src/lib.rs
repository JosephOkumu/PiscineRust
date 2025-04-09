#[derive(Debug, PartialEq)]
pub struct CipherError {
    pub expected: String,
}

pub fn cipher(original: &str, ciphered: &str) -> Result<(), CipherError> {
    // Create the correctly ciphered string
    let expected = original
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() {
                // For lowercase letters (a-z)
                (b'z' - (c as u8 - b'a')) as char
            } else if c.is_ascii_uppercase() {
                // For uppercase letters (A-Z)
                (b'Z' - (c as u8 - b'A')) as char
            } else {
                // Non-alphabetic characters remain unchanged
                c
            }
        })
        .collect::<String>();

    // Compare the provided ciphered string with the expected result
    if ciphered == expected {
        Ok(())
    } else {
        Err(CipherError { expected })
    }
}