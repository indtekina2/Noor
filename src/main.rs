mod cli;

fn main() {
    if let Err(error) = noor::run() {
        eprintln!("Error: {}", error);
    }
}