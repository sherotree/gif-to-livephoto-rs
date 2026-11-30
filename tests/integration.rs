use gif_to_livephoto::{
    add_live_photo_still_metadata, add_live_photo_video_metadata, convert_gif,
    convert_gif_with_options, create_asset_identifier, package_livp, ConvertOptions, Error,
};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn fixture_gif() -> &'static [u8] {
    include_bytes!("fixtures/sample.gif")
}

fn ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[test]
fn rejects_invalid_gif_bytes() {
    let err = convert_gif(b"not-a-gif").unwrap_err();
    assert!(matches!(err, Error::InvalidGif(_)));
}

#[test]
fn asset_identifier_is_uppercase_uuid() {
    let id = create_asset_identifier();
    assert_eq!(id.len(), 36);
    assert!(!id.chars().any(|c| c.is_ascii_lowercase()));
}

#[test]
fn package_livp_is_zip_with_jpg_and_mov() {
    let zip = package_livp(b"\xff\xd8\xff\xd9", b"\x00\x00\x00\x14ftypqt  ");
    assert_eq!(&zip[0..4], b"PK\x03\x04");
    let text = String::from_utf8_lossy(&zip);
    assert!(text.contains("IMG_0001.JPG"));
    assert!(text.contains("IMG_0001.MOV"));
}

#[test]
fn still_metadata_injects_exif_app1() {
    // Minimal JPEG: SOI + APP0 + SOF0 + SOS + EOI-ish payload built by ffmpeg fixture path,
    // but for unit test use a tiny hand-built JPEG with SOF0.
    let jpeg = minimal_jpeg(8, 8);
    let id = create_asset_identifier();
    let tagged = add_live_photo_still_metadata(&jpeg, &id).expect("still metadata");
    assert!(tagged.windows(2).any(|w| w == [0xff, 0xe1]));
    assert!(tagged.windows(id.len()).any(|w| w == id.as_bytes()));
    assert!(tagged.windows(9).any(|w| w == b"Apple iOS"));
}

#[test]
fn convert_sample_gif_end_to_end() {
    if !ffmpeg_available() {
        eprintln!("skipping convert_sample_gif_end_to_end: ffmpeg not available");
        return;
    }

    let options = ConvertOptions {
        preset: "ultrafast".into(),
        crf: 28,
        max_duration_secs: 3.0,
    };
    let result = convert_gif_with_options(fixture_gif(), &options).expect("convert");

    assert!(!result.package.asset_identifier.is_empty());
    assert_eq!(&result.package.jpeg[0..2], &[0xff, 0xd8]);
    assert!(result.package.mov.len() > 32);
    assert_eq!(&result.package.livp[0..4], b"PK\x03\x04");

    // MOV should contain still-image-time key and content identifier meta.
    let mov_text = String::from_utf8_lossy(&result.package.mov);
    assert!(mov_text.contains("still-image-time"));
    assert!(mov_text.contains("com.apple.quicktime.content.identifier"));
    assert!(mov_text.contains(&result.package.asset_identifier));

    // JPEG should contain the asset id MakerNote payload.
    assert!(result
        .package
        .jpeg
        .windows(result.package.asset_identifier.len())
        .any(|w| w == result.package.asset_identifier.as_bytes()));

    let out = temp_out("sample-out.livp");
    result.package.write_to_path(&out).expect("write livp");
    let written = fs::read(&out).expect("read livp");
    assert_eq!(written, result.package.livp);
    let _ = fs::remove_file(&out);
}

#[test]
fn video_metadata_requires_moov() {
    let id = create_asset_identifier();
    let err = add_live_photo_video_metadata(b"not-a-mov", &id).unwrap_err();
    assert!(matches!(err, Error::InvalidMedia(_)));
}

fn temp_out(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "gif-to-livephoto-test-{}-{name}",
        std::process::id()
    ));
    path
}

/// Tiny valid-enough JPEG with SOF0 so size parsing works.
fn minimal_jpeg(width: u16, height: u16) -> Vec<u8> {
    let mut jpeg = Vec::new();
    jpeg.extend_from_slice(&[0xff, 0xd8]); // SOI
                                           // APP0 JFIF
    jpeg.extend_from_slice(&[
        0xff, 0xe0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0x00, 0x01, 0x01, 0x00, 0x00, 0x01, 0x00,
        0x01, 0x00, 0x00,
    ]);
    // SOF0
    jpeg.extend_from_slice(&[0xff, 0xc0, 0x00, 0x0b, 0x08]);
    jpeg.extend_from_slice(&height.to_be_bytes());
    jpeg.extend_from_slice(&width.to_be_bytes());
    jpeg.extend_from_slice(&[0x01, 0x01, 0x11, 0x00]);
    // SOS + tiny payload + EOI
    jpeg.extend_from_slice(&[0xff, 0xda, 0x00, 0x08, 0x01, 0x01, 0x00, 0x00, 0x3f, 0x00]);
    jpeg.extend_from_slice(&[0x00, 0x00, 0xff, 0xd9]);
    jpeg
}
