//! Apple Live Photo still/video metadata helpers.
//!
//! The still JPEG gets an Exif MakerNote with the shared asset id. The MOV gets
//! a `com.apple.quicktime.content.identifier` meta atom plus a
//! `still-image-time` track whose sample points at the first frame.

use crate::error::{Error, Result};
use uuid::Uuid;

/// Still-image-time track template from AVFoundation.
/// Byte 28 is the track id; the last 4 bytes are the sample offset.
const STILL_IMAGE_TIME_TRAK: &[u8] = &[
    0x00, 0x00, 0x02, 0x3c, 0x74, 0x72, 0x61, 0x6b, 0x00, 0x00, 0x00, 0x5c, 0x74, 0x6b, 0x68, 0x64,
    0x00, 0x00, 0x00, 0x0f, 0xe6, 0xfd, 0x2b, 0x66, 0xe6, 0xfd, 0x2b, 0x66, 0x00, 0x00, 0x00, 0x02,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x24, 0x65, 0x64, 0x74, 0x73, 0x00, 0x00, 0x00, 0x1c,
    0x65, 0x6c, 0x73, 0x74, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x01, 0xb4, 0x6d, 0x64, 0x69, 0x61,
    0x00, 0x00, 0x00, 0x20, 0x6d, 0x64, 0x68, 0x64, 0x00, 0x00, 0x00, 0x00, 0xe6, 0xfd, 0x2b, 0x66,
    0xe6, 0xfd, 0x2b, 0x66, 0x00, 0x00, 0x02, 0x58, 0x00, 0x00, 0x00, 0x01, 0x55, 0xc4, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x34, 0x68, 0x64, 0x6c, 0x72, 0x00, 0x00, 0x00, 0x00, 0x6d, 0x68, 0x6c, 0x72,
    0x6d, 0x65, 0x74, 0x61, 0x61, 0x70, 0x70, 0x6c, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
    0x13, 0x43, 0x6f, 0x72, 0x65, 0x20, 0x4d, 0x65, 0x64, 0x69, 0x61, 0x20, 0x4d, 0x65, 0x74, 0x61,
    0x64, 0x61, 0x74, 0x61, 0x00, 0x00, 0x01, 0x58, 0x6d, 0x69, 0x6e, 0x66, 0x00, 0x00, 0x00, 0x20,
    0x67, 0x6d, 0x68, 0x64, 0x00, 0x00, 0x00, 0x18, 0x67, 0x6d, 0x69, 0x6e, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x40, 0x80, 0x00, 0x80, 0x00, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x38,
    0x68, 0x64, 0x6c, 0x72, 0x00, 0x00, 0x00, 0x00, 0x64, 0x68, 0x6c, 0x72, 0x61, 0x6c, 0x69, 0x73,
    0x61, 0x70, 0x70, 0x6c, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x17, 0x43, 0x6f, 0x72,
    0x65, 0x20, 0x4d, 0x65, 0x64, 0x69, 0x61, 0x20, 0x44, 0x61, 0x74, 0x61, 0x20, 0x48, 0x61, 0x6e,
    0x64, 0x6c, 0x65, 0x72, 0x00, 0x00, 0x00, 0x24, 0x64, 0x69, 0x6e, 0x66, 0x00, 0x00, 0x00, 0x1c,
    0x64, 0x72, 0x65, 0x66, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x0c,
    0x61, 0x6c, 0x69, 0x73, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xd4, 0x73, 0x74, 0x62, 0x6c,
    0x00, 0x00, 0x00, 0x70, 0x73, 0x74, 0x73, 0x64, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x60, 0x6d, 0x65, 0x62, 0x78, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x50, 0x6b, 0x65, 0x79, 0x73, 0x00, 0x00, 0x00, 0x48, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x30, 0x6b, 0x65, 0x79, 0x64, 0x6d, 0x64, 0x74, 0x61, 0x63, 0x6f, 0x6d, 0x2e,
    0x61, 0x70, 0x70, 0x6c, 0x65, 0x2e, 0x71, 0x75, 0x69, 0x63, 0x6b, 0x74, 0x69, 0x6d, 0x65, 0x2e,
    0x73, 0x74, 0x69, 0x6c, 0x6c, 0x2d, 0x69, 0x6d, 0x61, 0x67, 0x65, 0x2d, 0x74, 0x69, 0x6d, 0x65,
    0x00, 0x00, 0x00, 0x10, 0x64, 0x74, 0x79, 0x70, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x41,
    0x00, 0x00, 0x00, 0x18, 0x73, 0x74, 0x74, 0x73, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x1c, 0x73, 0x74, 0x73, 0x63,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x14, 0x73, 0x74, 0x73, 0x7a, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x14, 0x73, 0x74, 0x63, 0x6f,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x86, 0x5f,
];

const STILL_SAMPLE: &[u8] = &[0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x01, 0xff];

/// Create a new uppercase UUID asset identifier for pairing still + video.
pub fn create_asset_identifier() -> String {
    Uuid::new_v4().to_string().to_uppercase()
}

/// Inject Live Photo video metadata into an H.264 MOV.
pub fn add_live_photo_video_metadata(mov: &[u8], asset_id: &str) -> Result<Vec<u8>> {
    assert_asset_id(asset_id)?;
    let atoms = top_level_atoms(mov)?;
    let moov = atoms
        .iter()
        .find(|a| a.type_ == "moov")
        .ok_or_else(|| Error::InvalidMedia("encoded video is missing a movie header".into()))?;

    let sample_offset = (moov.offset + 8) as u32;
    let sample_mdat = atom(b"mdat", STILL_SAMPLE);
    let track_id = max_track_id(&mov[moov.offset..moov.offset + moov.size]) + 1;
    let trak = still_image_time_track(track_id, sample_offset);
    let meta = content_identifier_meta(asset_id);

    let mut moov_bytes = mov[moov.offset..moov.offset + moov.size].to_vec();
    update_next_track_id(&mut moov_bytes, track_id + 1)?;
    let mut grown = Vec::with_capacity(moov_bytes.len() + trak.len() + meta.len());
    grown.extend_from_slice(&moov_bytes);
    grown.extend_from_slice(&trak);
    grown.extend_from_slice(&meta);
    let grown_len = grown.len() as u32;
    write_u32_be(&mut grown, 0, grown_len);

    let mut out = Vec::with_capacity(mov.len() + sample_mdat.len() + trak.len() + meta.len());
    out.extend_from_slice(&mov[..moov.offset]);
    out.extend_from_slice(&sample_mdat);
    out.extend_from_slice(&grown);
    out.extend_from_slice(&mov[moov.offset + moov.size..]);
    Ok(out)
}

/// Inject Live Photo still metadata (Exif MakerNote) into a JPEG.
pub fn add_live_photo_still_metadata(jpeg: &[u8], asset_id: &str) -> Result<Vec<u8>> {
    assert_asset_id(asset_id)?;
    if jpeg.len() < 4 || jpeg[0] != 0xff || jpeg[1] != 0xd8 {
        return Err(Error::InvalidMedia(
            "could not build the Live Photo still image".into(),
        ));
    }
    let (width, height) = jpeg_size(jpeg)?;
    let exif = exif_segment(asset_id, width, height);
    let insert_at = app0_end(jpeg);
    let mut out = Vec::with_capacity(jpeg.len() + exif.len());
    out.extend_from_slice(&jpeg[..insert_at]);
    out.extend_from_slice(&exif);
    out.extend_from_slice(&jpeg[insert_at..]);
    Ok(out)
}

fn assert_asset_id(asset_id: &str) -> Result<()> {
    let ok = asset_id.len() == 36
        && asset_id
            .as_bytes()
            .iter()
            .enumerate()
            .all(|(i, &b)| match i {
                8 | 13 | 18 | 23 => b == b'-',
                _ => b.is_ascii_hexdigit() && !b.is_ascii_lowercase(),
            });
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidMedia("Live Photo asset id is invalid".into()))
    }
}

fn still_image_time_track(track_id: u32, sample_offset: u32) -> Vec<u8> {
    let mut trak = STILL_IMAGE_TIME_TRAK.to_vec();
    write_u32_be(&mut trak, 28, track_id);
    let last = trak.len() - 4;
    write_u32_be(&mut trak, last, sample_offset);
    trak
}

fn content_identifier_meta(asset_id: &str) -> Vec<u8> {
    let key = b"com.apple.quicktime.content.identifier";
    let hdlr = atom(
        b"hdlr",
        &concat(&[&u32_be(0), &u32_be(0), b"mdta", &[0u8; 12], &u16_be(0)]),
    );
    let key_entry = concat(&[&u32_be(8 + key.len() as u32), b"mdta", key]);
    let keys = atom(b"keys", &concat(&[&u32_be(0), &u32_be(1), &key_entry]));
    let value = atom(
        b"data",
        &concat(&[&u32_be(1), &u32_be(0), asset_id.as_bytes()]),
    );
    let item = concat(&[&u32_be(8 + value.len() as u32), &u32_be(1), &value]);
    let ilst = atom(b"ilst", &item);
    atom(b"meta", &concat(&[&hdlr, &keys, &ilst]))
}

fn exif_segment(asset_id: &str, width: u32, height: u32) -> Vec<u8> {
    let mut note = vec![0u8; 69];
    note[..9].copy_from_slice(b"Apple iOS");
    note[11] = 1;
    note[12..14].copy_from_slice(b"MM");
    note[15] = 1;
    note[17] = 0x11;
    note[19] = 2;
    note[23] = 37;
    note[27] = 0x20;
    note[32..32 + asset_id.len()].copy_from_slice(asset_id.as_bytes());

    let maker_offset = 0x50usize;
    let mut tiff = vec![0u8; maker_offset + note.len()];
    tiff[0..2].copy_from_slice(b"MM");
    write_u16_be(&mut tiff, 2, 42);
    write_u32_be(&mut tiff, 4, 8);
    write_u16_be(&mut tiff, 8, 1);
    write_u16_be(&mut tiff, 10, 0x8769);
    write_u16_be(&mut tiff, 12, 4);
    write_u32_be(&mut tiff, 14, 1);
    write_u32_be(&mut tiff, 18, 26);
    write_u16_be(&mut tiff, 26, 4);
    write_entry(
        &mut tiff,
        28,
        0x927c,
        7,
        note.len() as u32,
        maker_offset as u32,
    );
    write_entry(&mut tiff, 40, 0xa001, 3, 1, 1 << 16);
    write_entry(&mut tiff, 52, 0xa002, 4, 1, width);
    write_entry(&mut tiff, 64, 0xa003, 4, 1, height);
    tiff[maker_offset..maker_offset + note.len()].copy_from_slice(&note);

    let payload = concat(&[b"Exif\0\0", &tiff]);
    let mut segment = vec![0u8; 4 + payload.len()];
    segment[0] = 0xff;
    segment[1] = 0xe1;
    write_u16_be(&mut segment, 2, (payload.len() + 2) as u16);
    segment[4..].copy_from_slice(&payload);
    segment
}

fn write_entry(buf: &mut [u8], offset: usize, tag: u16, type_: u16, count: u32, value: u32) {
    write_u16_be(buf, offset, tag);
    write_u16_be(buf, offset + 2, type_);
    write_u32_be(buf, offset + 4, count);
    write_u32_be(buf, offset + 8, value);
}

fn jpeg_size(jpeg: &[u8]) -> Result<(u32, u32)> {
    let mut offset = 2usize;
    while offset + 9 < jpeg.len() {
        if jpeg[offset] != 0xff {
            break;
        }
        let marker = jpeg[offset + 1];
        if marker == 0xc0 || marker == 0xc2 {
            let height = u32::from(jpeg[offset + 5]) << 8 | u32::from(jpeg[offset + 6]);
            let width = u32::from(jpeg[offset + 7]) << 8 | u32::from(jpeg[offset + 8]);
            if width > 0 && height > 0 {
                return Ok((width, height));
            }
        }
        if marker == 0xda || marker == 0xd9 {
            break;
        }
        let length = usize::from(jpeg[offset + 2]) << 8 | usize::from(jpeg[offset + 3]);
        if length < 2 {
            break;
        }
        offset += 2 + length;
    }
    Err(Error::InvalidMedia(
        "could not read the still image size".into(),
    ))
}

fn app0_end(jpeg: &[u8]) -> usize {
    if jpeg.len() >= 6 && jpeg[2] == 0xff && jpeg[3] == 0xe0 {
        let length = usize::from(jpeg[4]) << 8 | usize::from(jpeg[5]);
        return 4 + length;
    }
    2
}

#[derive(Debug, Clone)]
struct Atom {
    type_: String,
    offset: usize,
    size: usize,
}

fn top_level_atoms(data: &[u8]) -> Result<Vec<Atom>> {
    let mut atoms = Vec::new();
    let mut offset = 0usize;
    while offset + 8 <= data.len() {
        let mut size = read_u32_be(data, offset)? as usize;
        let mut header = 8usize;
        if size == 1 {
            if offset + 16 > data.len() {
                break;
            }
            size = read_u64_be(data, offset + 8)? as usize;
            header = 16;
        }
        if size < header || offset + size > data.len() {
            return Err(Error::InvalidMedia(
                "encoded video structure is invalid".into(),
            ));
        }
        atoms.push(Atom {
            type_: decode_type(data, offset + 4),
            offset,
            size,
        });
        offset += size;
    }
    Ok(atoms)
}

fn max_track_id(moov: &[u8]) -> u32 {
    let mut max = 0u32;
    for index in 0..moov.len().saturating_sub(20) {
        if &moov[index..index + 4] != b"tkhd" {
            continue;
        }
        let version = moov[index + 4];
        let id_offset = if version == 0 { index + 16 } else { index + 24 };
        if id_offset + 4 > moov.len() {
            continue;
        }
        if let Ok(id) = read_u32_be(moov, id_offset) {
            max = max.max(id);
        }
    }
    max
}

fn update_next_track_id(moov: &mut [u8], next_id: u32) -> Result<()> {
    let mut offset = 8usize;
    while offset + 8 <= moov.len() {
        let size = read_u32_be(moov, offset)? as usize;
        if size < 8 || offset + size > moov.len() {
            break;
        }
        if decode_type(moov, offset + 4) == "mvhd" {
            let next_at = offset + size - 4;
            let current = read_u32_be(moov, next_at)?;
            write_u32_be(moov, next_at, current.max(next_id));
            return Ok(());
        }
        offset += size;
    }
    Err(Error::InvalidMedia(
        "encoded video is missing a movie header".into(),
    ))
}

fn atom(type_: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + body.len());
    out.extend_from_slice(&u32_be((8 + body.len()) as u32));
    out.extend_from_slice(type_);
    out.extend_from_slice(body);
    out
}

fn decode_type(data: &[u8], offset: usize) -> String {
    String::from_utf8_lossy(&data[offset..offset + 4]).into_owned()
}

fn concat(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}

fn u16_be(value: u16) -> [u8; 2] {
    value.to_be_bytes()
}

fn u32_be(value: u32) -> [u8; 4] {
    value.to_be_bytes()
}

fn write_u16_be(buf: &mut [u8], offset: usize, value: u16) {
    buf[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
}

fn write_u32_be(buf: &mut [u8], offset: usize, value: u32) {
    buf[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
}

fn read_u32_be(buf: &[u8], offset: usize) -> Result<u32> {
    let bytes = buf
        .get(offset..offset + 4)
        .ok_or_else(|| Error::InvalidMedia("truncated atom".into()))?;
    Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_u64_be(buf: &[u8], offset: usize) -> Result<u64> {
    let bytes = buf
        .get(offset..offset + 8)
        .ok_or_else(|| Error::InvalidMedia("truncated atom".into()))?;
    Ok(u64::from_be_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_id_is_uppercase_uuid() {
        let id = create_asset_identifier();
        assert!(assert_asset_id(&id).is_ok());
        assert_eq!(id.len(), 36);
        assert!(!id.chars().any(|c| c.is_ascii_lowercase()));
    }

    #[test]
    fn rejects_lowercase_asset_id() {
        assert!(assert_asset_id("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee").is_err());
    }
}
