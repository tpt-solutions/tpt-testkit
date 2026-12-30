//! A record codec: a little-endian `u32` id followed by a UTF-8 label. The starter tests check
//! that every record survives an encode and decode round trip.

/// A record with an id and a label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub id: u32,
    pub label: String,
}

/// Encodes a record as its 4-byte id followed by the label bytes.
#[must_use]
pub fn encode(record: &Record) -> Vec<u8> {
    let mut out = record.id.to_le_bytes().to_vec();
    out.extend_from_slice(record.label.as_bytes());
    out
}

/// Decodes bytes produced by [`encode`].
///
/// # Errors
///
/// Returns an error if the input is shorter than the 4-byte id, or the label is not UTF-8.
pub fn decode(bytes: &[u8]) -> Result<Record, String> {
    let (id, label) = bytes
        .split_first_chunk::<4>()
        .ok_or("record is shorter than its 4-byte id")?;
    let label = std::str::from_utf8(label).map_err(|e| format!("label is not UTF-8: {e}"))?;
    Ok(Record {
        id: u32::from_le_bytes(*id),
        label: label.to_owned(),
    })
}
