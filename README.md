# CSV to JSON Converter
A command-line tool written in Rust that converts CSV files into JSON format.
It reads structured CSV data, uses the header row as JSON keys, and writes the result as a JSON array. The tool also supports pretty-printed output and custom delimiters.

## Features
- Convert CSV files to JSON
- Use the first row as object keys
- Pretty-print JSON output
- Support custom delimiters
- Simple command-line interface

## Tech Stack
- Rust
- `clap` for command-line argument parsing
- `csv` for CSV parsing
- `serde_json` for JSON generation

## Usage
Run the tool from the project directory:
```
cargo run -- --input <file.csv> --output <file.json> [options]
```
Example:
```
cargo run -- --input ./testfiles/data.csv --output ./testfiles/data.json
```
Run the built executable after building the project:
```
target/release/csv2json.exe --input ./testfiles/data.csv --output ./testfiles/data.json
```