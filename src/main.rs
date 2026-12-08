use std::{path::PathBuf};

mod cli;
mod reader;

fn main() {
    if let Err(error) = noor::run() {
        eprintln!("Error: {}", error);
    }
}