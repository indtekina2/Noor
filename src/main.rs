use std::{path::PathBuf};

mod cli;
mod reader;

fn main() {
    match cli::arguments_parser() {
        Ok(arguments) => {
            match arguments.command {
                cli::Commands::Compile => {
                    println!("Compiling file: {}", arguments.file_name.display());
                    let result = reader::read_file(&arguments.file_name);
                    match result {
                        Ok(content) => {
                            println!("File content:\n{}", content);
                        }
                        Err(error) => {
                            println!("Error: {}", error);
                        }
                    }
                }
                cli::Commands::Build => {
                    println!("Future implementation for build command will go here.");
                }
            }
        }
        Err(error) => {
            println!("Error: {}", PathBuf::from(error).display());
        }
    }
}