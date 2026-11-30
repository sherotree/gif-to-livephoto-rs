//! Small CLI for converting a GIF into a Live Photo `.livp` package.
//!
//! Build with: `cargo run --features cli -- input.gif output.livp`

use gif_to_livephoto::{convert_file_with_options, ConvertOptions};
use std::env;
use std::process;

fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        print_usage();
        process::exit(if args.is_empty() { 1 } else { 0 });
    }

    let mut options = ConvertOptions::default();
    let mut positional = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--crf" => {
                i += 1;
                options.crf = args
                    .get(i)
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| die("--crf requires a number"));
            }
            "--preset" => {
                i += 1;
                options.preset = args
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| die("--preset requires a value"));
            }
            "--max-duration" => {
                i += 1;
                options.max_duration_secs = args
                    .get(i)
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| die("--max-duration requires a number"));
            }
            other if other.starts_with('-') => {
                eprintln!("Unknown option: {other}");
                print_usage();
                process::exit(1);
            }
            _ => positional.push(args[i].clone()),
        }
        i += 1;
    }

    if positional.is_empty() {
        print_usage();
        process::exit(1);
    }

    let input = &positional[0];
    let output = if positional.len() >= 2 {
        positional[1].clone()
    } else {
        default_output_name(input)
    };

    match convert_file_with_options(input, &options) {
        Ok(result) => {
            if let Err(err) = result.package.write_to_path(&output) {
                eprintln!("Failed to write {output}: {err}");
                process::exit(1);
            }
            println!(
                "Wrote {output} (asset id {}, JPEG {} bytes, MOV {} bytes, LIVP {} bytes)",
                result.package.asset_identifier,
                result.package.jpeg.len(),
                result.package.mov.len(),
                result.package.livp.len()
            );
        }
        Err(err) => {
            eprintln!("{err}");
            process::exit(1);
        }
    }
}

fn default_output_name(input: &str) -> String {
    let path = std::path::Path::new(input);
    match path.file_stem().and_then(|s| s.to_str()) {
        Some(stem) => format!("{stem}.livp"),
        None => "output.livp".to_string(),
    }
}

fn print_usage() {
    eprintln!(
        "gif-to-livephoto — convert an animated GIF into an iPhone Live Photo (.livp)\n\n\
         Usage:\n\
           gif-to-livephoto [OPTIONS] <input.gif> [output.livp]\n\n\
         Options:\n\
           --crf <N>             libx264 CRF (default: 23)\n\
           --preset <NAME>       libx264 preset (default: medium)\n\
           --max-duration <SEC>  max clip length in seconds (default: 3)\n\
           -h, --help            show this help\n\n\
         Requires ffmpeg on PATH. Output still is JPEG; libheif is not required."
    );
}

fn die(msg: &str) -> ! {
    eprintln!("{msg}");
    process::exit(1);
}
