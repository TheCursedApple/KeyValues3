use std::{fs, path::PathBuf, process};

use clap::{Parser, Subcommand, ValueEnum};

/// A CLI tool for formatting and converting Valve's KeyValues3 (KV3) files.
#[derive(Parser)]
#[command(
    name = "kv3-cli",
    bin_name = "kv3-cli",
    display_name = "kv3-cli",
    author = "The Cursed Apple <to@thecursedapple.com>",
    about,
    long_about = None,
    version = env!("CARGO_PKG_VERSION"),
)]
struct Args {
    /// Path to the input KV3 file to process.
    #[arg(short, long)]
    input: PathBuf,

    /// Action to perform on the input KV3 file.
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Format the KV3 file with standard indentation and line breaks.
    Format {
        /// Path to write the formatted KV3 output (if omitted, prints to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Converts a KV3 file to another specified format.
    Convert {
        /// Target format for conversion (currently only "json" is supported)
        #[arg(short, long, value_enum, default_value_t = Format::Json)]
        format: Format,

        /// Path to write the converted output (if omitted, prints to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

#[derive(ValueEnum, Clone, Debug)]
enum Format {
    /// JSON format
    Json,
}

fn main() {
    let args = Args::parse();

    let input = match fs::read_to_string(&args.input) {
        Ok(content) => content,
        Err(err) => {
            eprintln!(
                "Failed to read input file '{}': {}",
                args.input.display(),
                err
            );
            process::exit(1);
        }
    };
    let kv3_value = match kv3::from_str(&input) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("Failed to parse input file as KV3:\n{}", err);
            process::exit(1);
        }
    };

    match args.command {
        Command::Format { output } => {
            let kv3_string = kv3::to_string(&kv3_value);
            match output {
                Some(output) => {
                    if let Err(err) = fs::write(&output, kv3_string) {
                        eprintln!(
                            "Failed to write to output file '{}': {}",
                            output.display(),
                            err
                        );
                        process::exit(1);
                    }
                }
                None => print!("{}", kv3_string),
            }
        }

        Command::Convert { format, output } => match format {
            Format::Json => {
                let json_value = kv3::to_json(&kv3_value);
                let json_string = match serde_json::to_string_pretty(&json_value) {
                    Ok(s) => s,
                    Err(err) => {
                        eprintln!("Failed to serialize to JSON: {}", err);
                        process::exit(1);
                    }
                };
                match output {
                    Some(output) => {
                        if let Err(err) = fs::write(&output, json_string) {
                            eprintln!(
                                "Failed to write to output file '{}': {}",
                                output.display(),
                                err
                            );
                            process::exit(1);
                        }
                    }
                    None => println!("{}", json_string),
                }
            }
        },
    }
}
