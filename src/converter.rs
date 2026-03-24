use crate::cli::Args;
use serde_json::{Map, Value};
use std::{error::Error, fs};

pub fn run(args: Args) -> Result<(), Box<dyn Error>> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(args.delimiter as u8)
        .from_path(&args.input)?;

    let headers = reader.headers()?.clone();
    let mut rows = Vec::new();

    for record in reader.records() {
        let record = record?;
        let mut object = Map::new();

        for (header, field) in headers.iter().zip(record.iter()) {
            object.insert(header.to_string(), Value::String(field.to_string()));
        }

        rows.push(Value::Object(object));
    }

    let json_output = if args.pretty {
        serde_json::to_string_pretty(&rows)?
    } else {
        serde_json::to_string(&rows)?
    };

    fs::write(&args.output, json_output)?;

    Ok(())
}
