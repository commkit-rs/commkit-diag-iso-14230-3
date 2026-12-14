use crate::KwpNrc;

// Tables 89 and 92 use a two-byte DTC and a manufacturer-defined status width.
pub(crate) fn status_records(
    count: u8,
    records: &[u8],
) -> Result<impl ExactSizeIterator<Item = (u16, &[u8])>, KwpNrc> {
    let count = usize::from(count);
    let width = match count {
        0 if records.is_empty() => 3,
        0 => return Err(KwpNrc::INVALID_FORMAT),
        _ if records.len().is_multiple_of(count) && records.len() / count >= 3 => {
            records.len() / count
        }
        _ => return Err(KwpNrc::INVALID_FORMAT),
    };
    Ok(records
        .chunks_exact(width)
        .map(|record| (u16::from_be_bytes([record[0], record[1]]), &record[2..])))
}
