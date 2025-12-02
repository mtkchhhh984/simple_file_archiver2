use clap::{Parser, Subcommand};
mod compressor;
mod decompressor;
mod file_handler;
mod utils;

#[derive(Parser)]
#[command(name = "rz_archiver")]
#[command(about = "Simple File Archiver in Rust", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Compress {
        input: String,
        output: String,
    },
    Decompress {
        input: String,
        output: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Compress { input, output } => {
            if let Err(e) = compressor::compress_file(input, output) {
                eprintln!("Помилка при архівації: {}", e);
            } else {
                println!("Файл успішно заархівовано у {}", output);
            }
        }
        Commands::Decompress { input, output } => {
            if let Err(e) = decompressor::decompress_file(input, output) {
                eprintln!("Помилка при розархівації: {}", e);
            } else {
                println!("Архів {} успішно розпаковано у {}", input, output);
            }
        }
    }
}
