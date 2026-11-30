//! Convert a GIF file to a Live Photo `.livp` package.
//!
//! ```bash
//! cargo run --example basic -- tests/fixtures/sample.gif /tmp/sample.livp
//! ```

use gif_to_livephoto::{convert_file_with_options, ConvertOptions};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <input.gif> [output.livp]", args[0]);
        process::exit(1);
    }

    let input = &args[1];
    let output = args
        .get(2)
        .cloned()
        .unwrap_or_else(|| input.replace(".gif", ".livp"));

    println!("Converting {input} → {output}");

    let options = ConvertOptions {
        preset: "veryfast".into(),
        ..ConvertOptions::default()
    };

    match convert_file_with_options(input, &options) {
        Ok(result) => {
            if let Err(err) = result.package.write_to_path(&output) {
                eprintln!("write failed: {err}");
                process::exit(1);
            }
            println!("asset id: {}", result.package.asset_identifier);
            println!("JPEG: {} bytes", result.package.jpeg.len());
            println!("MOV:  {} bytes", result.package.mov.len());
            println!("LIVP: {} bytes", result.package.livp.len());
        }
        Err(err) => {
            eprintln!("{err}");
            process::exit(1);
        }
    }
}
