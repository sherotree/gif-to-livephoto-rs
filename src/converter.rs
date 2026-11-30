//! GIF → Live Photo conversion via ffmpeg.

use crate::error::{Error, Result};
use crate::livp::LivePhotoPackage;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// Options controlling GIF → Live Photo conversion.
#[derive(Debug, Clone)]
pub struct ConvertOptions {
    /// Maximum video duration in seconds (Apple Live Photos are short).
    /// Default: `3.0`.
    pub max_duration_secs: f64,
    /// libx264 CRF quality (lower = higher quality). Default: `23`.
    pub crf: u8,
    /// libx264 preset. Default: `"medium"`.
    pub preset: String,
}

impl Default for ConvertOptions {
    fn default() -> Self {
        Self {
            max_duration_secs: 3.0,
            crf: 23,
            preset: "medium".to_string(),
        }
    }
}

/// Result of a successful conversion.
#[derive(Debug, Clone)]
pub struct ConvertResult {
    /// Complete Live Photo package (JPEG + MOV + `.livp` ZIP).
    pub package: LivePhotoPackage,
}

/// Convert GIF bytes into a Live Photo package.
///
/// Requires **ffmpeg** on `PATH`. Returns [`Error::FfmpegNotFound`] when missing.
///
/// # Examples
///
/// ```no_run
/// use gif_to_livephoto::convert_gif;
///
/// let gif = std::fs::read("animation.gif").unwrap();
/// let result = convert_gif(&gif).unwrap();
/// result.package.write_to_path("out.livp").unwrap();
/// ```
pub fn convert_gif(gif_data: &[u8]) -> Result<ConvertResult> {
    convert_gif_with_options(gif_data, &ConvertOptions::default())
}

/// Convert GIF bytes with custom options.
pub fn convert_gif_with_options(
    gif_data: &[u8],
    options: &ConvertOptions,
) -> Result<ConvertResult> {
    ensure_ffmpeg()?;
    if gif_data.len() < 6 || &gif_data[0..3] != b"GIF" {
        return Err(Error::InvalidGif(
            "missing GIF signature (expected GIF87a/GIF89a)".into(),
        ));
    }

    let work = WorkDir::new()?;
    let gif_path = work.path("input.gif");
    let mov_path = work.path("video.mov");
    let jpg_path = work.path("still.jpg");
    fs::write(&gif_path, gif_data)?;

    encode_mov(&gif_path, &mov_path, options)?;
    extract_still(&gif_path, &jpg_path)?;

    let jpeg = fs::read(&jpg_path)?;
    let mov = fs::read(&mov_path)?;
    if jpeg.is_empty() || jpeg[0] != 0xff {
        return Err(Error::FfmpegFailed {
            step: "still extraction",
            status: None,
            stderr: "ffmpeg produced an empty or non-JPEG still".into(),
        });
    }
    if mov.len() < 8 {
        return Err(Error::FfmpegFailed {
            step: "video encoding",
            status: None,
            stderr: "ffmpeg produced an empty movie".into(),
        });
    }

    let package = LivePhotoPackage::from_parts(&jpeg, &mov)?;
    Ok(ConvertResult { package })
}

/// Convert a GIF file path into a Live Photo package.
pub fn convert_file<P: AsRef<Path>>(gif_path: P) -> Result<ConvertResult> {
    let data = fs::read(gif_path)?;
    convert_gif(&data)
}

/// Convert a GIF file with custom options.
pub fn convert_file_with_options<P: AsRef<Path>>(
    gif_path: P,
    options: &ConvertOptions,
) -> Result<ConvertResult> {
    let data = fs::read(gif_path)?;
    convert_gif_with_options(&data, options)
}

fn ensure_ffmpeg() -> Result<()> {
    match Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
    {
        Ok(status) if status.success() => Ok(()),
        Ok(_) | Err(_) => Err(Error::FfmpegNotFound),
    }
}

fn encode_mov(gif: &Path, mov: &Path, options: &ConvertOptions) -> Result<()> {
    let duration = format!("{}", options.max_duration_secs);
    let crf = options.crf.to_string();
    let output = Command::new("ffmpeg")
        .args([
            "-y",
            "-i",
            path_str(gif)?,
            "-t",
            &duration,
            "-vf",
            "scale=trunc(iw/2)*2:trunc(ih/2)*2",
            "-pix_fmt",
            "yuv420p",
            "-c:v",
            "libx264",
            "-preset",
            &options.preset,
            "-crf",
            &crf,
            "-an",
            path_str(mov)?,
        ])
        .output()
        .map_err(|_| Error::FfmpegNotFound)?;

    if !output.status.success() {
        return Err(Error::FfmpegFailed {
            step: "H.264 encoding",
            status: Some(output.status),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    Ok(())
}

fn extract_still(gif: &Path, jpg: &Path) -> Result<()> {
    let output = Command::new("ffmpeg")
        .args([
            "-y",
            "-i",
            path_str(gif)?,
            "-frames:v",
            "1",
            "-q:v",
            "3",
            path_str(jpg)?,
        ])
        .output()
        .map_err(|_| Error::FfmpegNotFound)?;

    if !output.status.success() {
        return Err(Error::FfmpegFailed {
            step: "still extraction",
            status: Some(output.status),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    Ok(())
}

fn path_str(path: &Path) -> Result<&str> {
    path.to_str().ok_or_else(|| {
        Error::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "path is not valid UTF-8",
        ))
    })
}

struct WorkDir {
    dir: PathBuf,
}

impl WorkDir {
    fn new() -> Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("gif-to-livephoto-{nanos}"));
        fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_gif() {
        let err = convert_gif(b"not a gif").unwrap_err();
        assert!(matches!(err, Error::InvalidGif(_)));
    }
}
