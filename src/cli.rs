use std::env;
use std::path::PathBuf;

pub enum Commands {
    Compile,
    Build,
}

pub struct Arguments {
    pub command: Commands,
    pub file_name: PathBuf,
}

pub fn arguments_parser() -> Result<Arguments, PathBuf> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        return Err("Usage: noor <command> <file_name>".into());
    }

    let command = match args[1].as_str() {
        "compile" => Commands::Compile,
        "build" => Commands::Build,
        _ => {
            return Err(format!("Unknown command: {}", args[1]).into());
        }
    };

    let file_name = PathBuf::from(&args[2]);

    Ok(Arguments { command, file_name })
}