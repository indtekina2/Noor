pub mod cli;
pub mod reader;
pub mod commands;
pub mod lexer;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let arguments = cli::arguments_parser()
        .map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("Error parsing arguments: {}", e.to_string_lossy()),
            )
        })?;

    commands::execute(arguments)?;

    Ok(())
}