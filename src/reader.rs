use std::{fs, path::{Path, PathBuf}};

pub struct NoorFile {
    pub file_name: PathBuf,
    pub content: String,
}

pub fn read_file(file_name: &Path) -> Result<NoorFile, String> {
    let extension = file_name.extension();

    if extension != Some(std::ffi::OsStr::new("noor")) {
        return Err("Invalid file extension. Expected .noor".to_string());
    }

    match fs::read_to_string(file_name) {
        Ok(content) => Ok(NoorFile {
            file_name: file_name.to_path_buf(),
            content,
        }),
        Err(e) => Err(format!(
            "Failed to read file '{}': {}",
            file_name.display(),
            e
        )),
    }
}
