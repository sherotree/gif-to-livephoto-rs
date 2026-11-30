//! Convert animated GIFs into iPhone-compatible Live Photo packages.
//!
//! Reference tool: <https://www.uwarp.design/gif-to-livephoto>
//!
//! A Live Photo (`.livp`) is a ZIP package containing a still JPEG and an
//! H.264 MOV that share one Apple content identifier. The movie also carries a
//! `still-image-time` track so Photos can pair the still with the video.
//!
//! # System requirements
//!
//! - **ffmpeg** must be installed and available on `PATH`. The library shells
//!   out to ffmpeg to decode the GIF, encode H.264, and extract the still.
//! - Output stills are **JPEG** (not HEIC). **libheif** is therefore **not**
//!   required for this crate. If you later convert stills to HEIC yourself,
//!   install libheif / `heif-enc` separately.
//!
//! Missing ffmpeg produces a clear [`Error::FfmpegNotFound`].

#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod converter;
mod error;
mod livp;
mod metadata;
mod zip;

pub use converter::{
    convert_file, convert_file_with_options, convert_gif, convert_gif_with_options, ConvertOptions,
    ConvertResult,
};
pub use error::{Error, Result};
pub use livp::{package_livp, LivePhotoPackage};
pub use metadata::{
    add_live_photo_still_metadata, add_live_photo_video_metadata, create_asset_identifier,
};

/// Crate version string.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
