use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};

use crate::{
    consts::{BRAND, CLOSURE_UUID, SLOT_A_UUID, SLOT_B_UUID, SLOT_SIZE},
    tracks::Recording,
    Error, Result,
};

pub const MAX_METADATA: usize = 64 * 1024 * 1024;
const BOX_HEADER: usize = 24;
const INDEX_BYTES: usize = 16;

/// Brands a finished take and appends its first metadata with reserved slots.
pub fn finalize(path: &Path, recording: &Recording) -> Result<()> {
    let payload = payload(recording)?;
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    let mut header = [0; 12];
    file.read_exact(&mut header)?;
    if &header[4..8] != b"ftyp" {
        return Err(Error::Invalid("Missing media file type box".into()));
    }
    file.seek(SeekFrom::Start(8))?;
    file.write_all(&BRAND)?;
    append(&mut file, &payload, SLOT_SIZE - BOX_HEADER)
}

/// Appends edited metadata; readers prefer the last valid index.
pub fn save(path: &Path, recording: &Recording) -> Result<()> {
    let payload = payload(recording)?;
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    let mut header = [0; 12];
    file.read_exact(&mut header)?;
    if &header[4..8] != b"ftyp" || header[8..12] != BRAND {
        return Err(Error::Invalid("Not an Estela recording".into()));
    }
    // Compact slots keep repeated saves small; media bytes are never rewritten.
    append(&mut file, &payload, INDEX_BYTES)
}

fn payload(recording: &Recording) -> Result<Vec<u8>> {
    recording.validate()?;
    let payload = serde_json::to_vec(recording)?;
    if payload.len() > MAX_METADATA {
        return Err(Error::Invalid(
            "Recording metadata exceeds the size limit".into(),
        ));
    }
    Ok(payload)
}

fn append(file: &mut File, payload: &[u8], slot_length: usize) -> Result<()> {
    let offset = file.seek(SeekFrom::End(0))?;
    write_box(file, CLOSURE_UUID, payload)?;
    let mut index = Vec::with_capacity(slot_length);
    index.extend_from_slice(&offset.to_be_bytes());
    index.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    index.extend_from_slice(&crc32fast::hash(payload).to_be_bytes());
    index.resize(slot_length.max(INDEX_BYTES), 0);
    write_box(file, SLOT_A_UUID, &index)?;
    file.sync_all()?;
    write_box(file, SLOT_B_UUID, &index)?;
    file.sync_all()?;
    Ok(())
}

fn write_box(writer: &mut impl Write, uuid: [u8; 16], payload: &[u8]) -> Result<()> {
    let length = u32::try_from(payload.len() + BOX_HEADER)
        .map_err(|_| Error::Invalid("Metadata box is too large".into()))?;
    writer.write_all(&length.to_be_bytes())?;
    writer.write_all(b"uuid")?;
    writer.write_all(&uuid)?;
    writer.write_all(payload)?;
    Ok(())
}
