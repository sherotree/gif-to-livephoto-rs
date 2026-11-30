# gif-to-livephoto

[GIF to Live Photo](https://www.uwarp.design/gif-to-livephoto)

Rust library that converts an animated GIF into an iPhone-usable Live Photo package (`.livp`): a paired JPEG still + H.264 MOV sharing one Apple content identifier, wrapped as a ZIP archive Photos can import.

Crate: **`gif-to-livephoto`** on crates.io (version 0.1.0 prepared; **not published yet**).

Repository: <https://github.com/sherotree/gif-to-livephoto-rs>

## System requirements

| Dependency | Required? | Role |
| --- | --- | --- |
| **ffmpeg** (with `libx264`) | **Yes** | Decode GIF frames, encode H.264 MOV, extract JPEG still |
| **libheif** / `heif-enc` | No | Not used. This crate writes **JPEG** stills (not HEIC). Install libheif only if you convert the still to HEIC yourself after export. |

Install ffmpeg:

- macOS: `brew install ffmpeg`
- Ubuntu/Debian: `sudo apt install ffmpeg`
- Windows: <https://ffmpeg.org/download.html>

If ffmpeg is missing, the API returns [`Error::FfmpegNotFound`](./src/error.rs) with install hints.

## Install

```toml
[dependencies]
gif-to-livephoto = { git = "https://github.com/sherotree/gif-to-livephoto-rs" }
```

Optional CLI binary:

```toml
gif-to-livephoto = { git = "https://github.com/sherotree/gif-to-livephoto-rs", features = ["cli"] }
```

## Quick start

```rust
use gif_to_livephoto::convert_file;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let result = convert_file("animation.gif")?;
    result.package.write_to_path("animation.livp")?;
    println!("asset id: {}", result.package.asset_identifier);
    Ok(())
}
```

From bytes:

```rust
use gif_to_livephoto::{convert_gif, ConvertOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gif = std::fs::read("animation.gif")?;
    let result = convert_gif(&gif)?;
    // Or with options:
    let _ = gif_to_livephoto::convert_gif_with_options(
        &gif,
        &ConvertOptions {
            max_duration_secs: 3.0,
            crf: 23,
            preset: "medium".into(),
        },
    )?;
    std::fs::write("out.livp", &result.package.livp)?;
    Ok(())
}
```

## What a `.livp` contains

A `.livp` file is a **ZIP** (store-only) with two entries:

| Entry | Format | Notes |
| --- | --- | --- |
| `IMG_0001.JPG` | JPEG still | First GIF frame + Exif MakerNote with Apple content identifier |
| `IMG_0001.MOV` | H.264 QuickTime | Even-dimension scaled clip (max 3s), same content identifier in `meta`, plus a `still-image-time` track |

Apple Photos pairs the still and movie via the shared identifier and still-image-time sample. Native camera Live Photos may use HEIC + HEVC; this library matches the public tool and emits **JPEG + H.264**.

## API

| Export | Role |
| --- | --- |
| `convert_file(path)` | Read a GIF path and convert |
| `convert_file_with_options(path, opts)` | Same with encoding options |
| `convert_gif(bytes)` | Convert GIF bytes |
| `convert_gif_with_options(bytes, opts)` | Same with encoding options |
| `ConvertOptions` | `max_duration_secs`, `crf`, `preset` |
| `ConvertResult` / `LivePhotoPackage` | Package with `jpeg`, `mov`, `livp`, `asset_identifier` |
| `package.write_to_path(path)` | Write `.livp` ZIP to disk |
| `package_livp(jpeg, mov)` | ZIP still + movie without re-encoding |
| `create_asset_identifier()` | Uppercase UUID asset id |
| `add_live_photo_still_metadata(jpeg, id)` | Inject MakerNote into JPEG |
| `add_live_photo_video_metadata(mov, id)` | Inject content id + still-image-time into MOV |
| `Error` / `Result` | Typed errors (`FfmpegNotFound`, `FfmpegFailed`, …) |

## CLI

```bash
cargo run --features cli -- tests/fixtures/sample.gif /tmp/sample.livp
```

Options: `--crf`, `--preset`, `--max-duration`.

## Examples

```bash
cargo run --example basic -- tests/fixtures/sample.gif /tmp/sample.livp
```

## Checks

```bash
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps
```

Integration tests that encode video require ffmpeg. Pure packaging/metadata tests do not.

## Importing on iPhone

1. AirDrop or copy the `.livp` file to the iPhone.
2. Open it from Files and save to Photos.
3. Press and hold in Photos to play motion, or set as Live wallpaper.

## License

MIT. See [LICENSE](./LICENSE).

Author: Sherotree (<https://github.com/sherotree>)
