use std::fs::{OpenOptions, File};
use std::io::Write;
use std::path::Path;

pub fn open_or_create<P: AsRef<Path>>(path: &P, content: &str) {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .append(true)
        .open(path)
        .unwrap_or_else(|e| panic!("Failed to open or create file: {}", e));
    
    file.write_all(content.as_bytes())
        .unwrap_or_else(|e| panic!("Failed to write to file: {}", e));
}