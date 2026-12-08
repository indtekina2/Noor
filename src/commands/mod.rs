use crate::cli::Arguments;

pub mod compile;
pub mod build;

pub fn execute(
    arguments: Arguments
) -> Result<(), Box<dyn std::error::Error>> {

    match arguments.command {
        crate::cli::Commands::Compile => {
            compile::execute(arguments.file_name)
        }

        crate::cli::Commands::Build => {
            build::execute(arguments.file_name)
        }
    }
}