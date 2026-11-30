//! Minimal store-only ZIP writer used for `.livp` packages.

use std::io::Write;

/// A single uncompressed ZIP entry.
pub(crate) struct ZipEntry<'a> {
    pub name: &'a str,
    pub bytes: &'a [u8],
}

/// Write a store-only (no compression) ZIP archive.
pub(crate) fn write_stored_zip(entries: &[ZipEntry<'_>]) -> Vec<u8> {
    let mut locals = Vec::new();
    let mut centrals = Vec::new();
    let mut offset: u32 = 0;

    for entry in entries {
        let name = entry.name.as_bytes();
        let crc = crc32(entry.bytes);
        let size = entry.bytes.len() as u32;

        let mut local = Vec::with_capacity(30 + name.len() + entry.bytes.len());
        local.extend_from_slice(&0x0403_4b50u32.to_le_bytes()); // local file header
        local.extend_from_slice(&20u16.to_le_bytes()); // version needed
        local.extend_from_slice(&0u16.to_le_bytes()); // flags
        local.extend_from_slice(&0u16.to_le_bytes()); // method = store
        local.extend_from_slice(&0u16.to_le_bytes()); // mod time
        local.extend_from_slice(&0u16.to_le_bytes()); // mod date
        local.extend_from_slice(&crc.to_le_bytes());
        local.extend_from_slice(&size.to_le_bytes());
        local.extend_from_slice(&size.to_le_bytes());
        local.extend_from_slice(&(name.len() as u16).to_le_bytes());
        local.extend_from_slice(&0u16.to_le_bytes()); // extra length
        local.extend_from_slice(name);
        local.extend_from_slice(entry.bytes);
        locals.push(local);

        let mut central = Vec::with_capacity(46 + name.len());
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes()); // central header
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0u16.to_le_bytes()); // flags
        central.extend_from_slice(&0u16.to_le_bytes()); // method
        central.extend_from_slice(&0u16.to_le_bytes()); // mod time
        central.extend_from_slice(&0u16.to_le_bytes()); // mod date
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra
        central.extend_from_slice(&0u16.to_le_bytes()); // comment
        central.extend_from_slice(&0u16.to_le_bytes()); // disk start
        central.extend_from_slice(&0u16.to_le_bytes()); // int attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // ext attrs
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name);
        centrals.push(central);

        offset += locals.last().map(|v| v.len() as u32).unwrap_or(0);
    }

    let central_size: u32 = centrals.iter().map(|c| c.len() as u32).sum();
    let mut out = Vec::new();
    for local in &locals {
        out.extend_from_slice(local);
    }
    for central in &centrals {
        out.extend_from_slice(central);
    }

    let mut end = [0u8; 22];
    end[0..4].copy_from_slice(&0x0605_4b50u32.to_le_bytes());
    end[8..10].copy_from_slice(&(entries.len() as u16).to_le_bytes());
    end[10..12].copy_from_slice(&(entries.len() as u16).to_le_bytes());
    end[12..16].copy_from_slice(&central_size.to_le_bytes());
    end[16..20].copy_from_slice(&offset.to_le_bytes());
    out.extend_from_slice(&end);
    out
}

/// Write a store-only ZIP archive to a writer.
#[allow(dead_code)]
pub(crate) fn write_stored_zip_to<W: Write>(
    writer: &mut W,
    entries: &[ZipEntry<'_>],
) -> std::io::Result<()> {
    writer.write_all(&write_stored_zip(entries))
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in bytes {
        let idx = ((crc ^ u32::from(byte)) & 0xff) as usize;
        crc = CRC_TABLE[idx] ^ (crc >> 8);
    }
    !crc
}

static CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = if (crc & 1) != 0 {
                0xedb8_8320 ^ (crc >> 1)
            } else {
                crc >> 1
            };
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip_has_local_and_central_signatures() {
        let zip = write_stored_zip(&[ZipEntry {
            name: "IMG_0001.JPG",
            bytes: b"\xff\xd8\xff",
        }]);
        assert_eq!(&zip[0..4], &[0x50, 0x4b, 0x03, 0x04]);
        assert!(zip.windows(4).any(|w| w == [0x50, 0x4b, 0x01, 0x02]));
        assert!(zip.windows(4).any(|w| w == [0x50, 0x4b, 0x05, 0x06]));
    }
}
