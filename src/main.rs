use clap::Parser;
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "joaju-sequence")]
#[command(about = "Deterministic temporal sequence diagrams generator for Typst and SVG", long_about = None)]
struct Cli {
    /// Input file containing sequence diagram definition
    #[arg(value_name = "FILE")]
    input: Option<PathBuf>,

    /// Output format: typst or svg
    #[arg(short, long, default_value = "typst")]
    format: String,

    /// Output destination file
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() {
    let cli = Cli::parse();
    let content = match cli.input {
        Some(path) => fs::read_to_string(path).expect("Failed to read input file"),
        None => {
            use std::io::Read;
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .expect("Failed to read stdin");
            buf
        }
    };

    let result = if cli.format == "svg" {
        joaju_sequence::render_sequence_svg(&content).expect("Failed to render SVG")
    } else {
        joaju_sequence::render_sequence_typst(&content).expect("Failed to render Typst")
    };

    match cli.output {
        Some(out) => fs::write(out, result).expect("Failed to write output"),
        None => println!("{}", result),
    }
}
