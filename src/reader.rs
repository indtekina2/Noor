use std::fs::File;
use std::io::{BufReader, prelude::*};
use std::path::{Path, PathBuf};

pub struct NoorFile {
    pub file_name: PathBuf,
    pub content_chunk: String,
}

pub fn read_file(file_name: &PathBuf) -> Result<NoorFile, String> {
    let extension = file_name.extension();

    if extension != Some(std::ffi::OsStr::new("noor")) {
        return Err("Invalid file extension. Expected .noor".to_string());
    }

    // Implementing incremental buffer reading to handle large files
    let f: File = File::open(file_name).map_err(|e| e.to_string())?;

    let f = BufReader::new(f);

    let f = File::open(file_name).map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(f);

    let mut content = String::new();
    let mut line = String::new();

    loop {
        line.clear();

        let bytes_read = reader.read_line(&mut line).map_err(|e| e.to_string())?;

        if bytes_read == 0 {
            break;
        }

        content.push_str(&line);
    }

    Ok(
      NoorFile { 
        file_name: file_name.clone(),
        content_chunk: content 
    }
    )
}
