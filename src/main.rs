mod cli;
mod converter;

use clap::Parser;
use cli::Args;

fn main() {
    let args = Args::parse();

    match converter::run(args) {
        Ok(()) => println!("Done."),
        Err(err) => eprintln!("Error: {}", err),
    }
}
