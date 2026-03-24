use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "csv2json")]
pub struct Args {
    #[arg(long)]
    pub input: PathBuf,

    #[arg(long)]
    pub output: PathBuf,

    #[arg(long)]
    pub pretty: bool,

    #[arg(long, default_value = ",")]
    pub delimiter: char,
}
