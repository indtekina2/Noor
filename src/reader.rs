use std::{fs, path::PathBuf};

pub fn read_file(file_name: &PathBuf) -> Result<String, String> {
    match fs::read_to_string(file_name) {
        Ok(content) => Ok(content),
        Err(_) => Err(format!("Failed to read file: {}", file_name.display())),
    } 
}
