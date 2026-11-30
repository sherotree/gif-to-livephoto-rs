//! `.livp` packaging: ZIP with paired still + movie.

use crate::error::Result;
use crate::metadata::{
    add_live_photo_still_metadata, add_live_photo_video_metadata, create_asset_identifier,
};
use crate::zip::{write_stored_zip, ZipEntry};
use std::fs;
use std::path::Path;

/// A complete Live Photo package ready to write as `.livp`.
#[derive(Debug, Clone)]
pub struct LivePhotoPackage {
    /// Shared Apple content / asset identifier (uppercase UUID).
    pub asset_identifier: String,
    /// JPEG still with Live Photo MakerNote metadata.
    pub jpeg: Vec<u8>,
    /// H.264 MOV with content identifier + still-image-time track.
    pub mov: Vec<u8>,
    /// ZIP bytes of the `.livp` package (`IMG_0001.JPG` + `IMG_0001.MOV`).
    pub livp: Vec<u8>,
}

impl LivePhotoPackage {
    /// Build a package from raw JPEG and MOV bytes (metadata is injected).
    pub fn from_parts(jpeg: &[u8], mov: &[u8]) -> Result<Self> {
        let asset_identifier = create_asset_identifier();
        let jpeg = add_live_photo_still_metadata(jpeg, &asset_identifier)?;
        let mov = add_live_photo_video_metadata(mov, &asset_identifier)?;
        let livp = package_livp(&jpeg, &mov);
        Ok(Self {
            asset_identifier,
            jpeg,
            mov,
            livp,
        })
    }

    /// Write the `.livp` ZIP bytes to a file path.
    pub fn write_to_path<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        fs::write(path, &self.livp)?;
        Ok(())
    }
}

/// Package a still JPEG and MOV into a `.livp` ZIP archive.
///
/// Entry names match the web tool: `IMG_0001.JPG` and `IMG_0001.MOV`.
pub fn package_livp(jpeg: &[u8], mov: &[u8]) -> Vec<u8> {
    write_stored_zip(&[
        ZipEntry {
            name: "IMG_0001.JPG",
            bytes: jpeg,
        },
        ZipEntry {
            name: "IMG_0001.MOV",
            bytes: mov,
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_contains_expected_names() {
        let zip = package_livp(b"\xff\xd8\xff", b"ftyp");
        let as_str = String::from_utf8_lossy(&zip);
        assert!(as_str.contains("IMG_0001.JPG"));
        assert!(as_str.contains("IMG_0001.MOV"));
    }
}
