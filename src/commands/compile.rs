use std::path::PathBuf;
use crate::{lexer::lexer, reader};

pub fn execute(file_name: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    println!("The file is being compiled: {:?}", file_name);
    let content = reader::read_file(&file_name)?;
    println!("File content: {} \n", content.content_chunk);

    let tokens = lexer(&content.content_chunk);

    println!("{:#?}", tokens);
    Ok(())
}