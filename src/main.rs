use clap::Parser;

use taskflow::cli::{Cli, run_with_repository};
use taskflow::repository::JsonFileRepository;

fn main() {
    let cli = Cli::parse();

    if let Err(error) = run_with_repository(cli, JsonFileRepository::default()) {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
