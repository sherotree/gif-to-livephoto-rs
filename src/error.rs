use std::fmt;
use std::io;
use std::process::ExitStatus;

/// Errors returned by this crate.
#[derive(Debug)]
pub enum Error {
    /// ffmpeg was not found on `PATH`.
    FfmpegNotFound,
    /// ffmpeg ran but exited with a non-success status or empty output.
    FfmpegFailed {
        /// Human-readable context for the failed step.
        step: &'static str,
        /// Process exit status when available.
        status: Option<ExitStatus>,
        /// Captured stderr from ffmpeg (may be truncated).
        stderr: String,
    },
    /// Input bytes are not a usable GIF.
    InvalidGif(String),
    /// Encoded media structure was not what Live Photo packaging expects.
    InvalidMedia(String),
    /// Underlying I/O failure.
    Io(io::Error),
}

/// Result alias for this crate.
pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::FfmpegNotFound => write!(
                f,
                "ffmpeg was not found on PATH. Install it first:\n\
                 - macOS: brew install ffmpeg\n\
                 - Ubuntu/Debian: sudo apt install ffmpeg\n\
                 - Windows: https://ffmpeg.org/download.html\n\
                 Note: this crate writes JPEG stills; libheif is not required."
            ),
            Error::FfmpegFailed {
                step,
                status,
                stderr,
            } => {
                write!(f, "ffmpeg failed during {step}")?;
                if let Some(status) = status {
                    write!(f, " ({status})")?;
                }
                if !stderr.trim().is_empty() {
                    write!(f, ": {}", truncate(stderr, 400))?;
                }
                Ok(())
            }
            Error::InvalidGif(msg) => write!(f, "invalid GIF: {msg}"),
            Error::InvalidMedia(msg) => write!(f, "invalid media: {msg}"),
            Error::Io(err) => write!(f, "I/O error: {err}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Error::Io(value)
    }
}

fn truncate(input: &str, max: usize) -> String {
    let trimmed = input.trim();
    if trimmed.chars().count() <= max {
        trimmed.to_string()
    } else {
        let short: String = trimmed.chars().take(max).collect();
        format!("{short}…")
    }
}
