//! Independent descriptor-only scalar ADD without gallery property snapshots.
pub mod rows;
use super::typed_fields::{self, DescriptorKind, Kind};
use crate::fixtures::access::generated_record_insert::placement::{self, Pages};

/// Append one explicit declaration, preserving every catalog/property/user byte.
/// Text sort bytes are literal source expectations, not a production-reader call.
pub fn after(
    before: &[u8],
    definition: u32,
    name: &str,
    kind: Kind,
    text_order: [u8; 4],
) -> Vec<u8> {
    assert!(!matches!(
        kind,
        Kind::ShortText {
            compression: true,
            ..
        }
    ));
    typed_fields::descriptor_after(
        before,
        definition,
        name,
        DescriptorKind::Scalar(kind),
        text_order,
    )
}

/// Append an explicit native9 variable Binary descriptor, with no properties.
/// Historical records and all catalog/property/index/data bytes stay literal.
pub fn binary_after(before: &[u8], definition: u32, name: &str, bytes: u16) -> Vec<u8> {
    typed_fields::descriptor_after(
        before,
        definition,
        name,
        DescriptorKind::Binary { bytes },
        [0; 4],
    )
}

/// Append an independently resolved generated-ID/Score/Currency record.
/// Only ID generation comes from the actual retained LAST/primary fixture law;
/// callers explicitly supply resolved companion values or NULL, never inferred
/// gallery defaults for the new unadorned declaration.
pub fn append_currency(
    before: &[u8],
    definition: u32,
    score: Option<i32>,
    amount: Option<i64>,
) -> Vec<u8> {
    let base = definition as usize * 4096;
    assert_eq!(&before[base + 41..base + 47], &[3, 0, 0, 0, 3, 0]);
    assert_eq!(&before[base + 47..base + 55], &[1, 0, 0, 0, 1, 0, 0, 0]);
    for (at, kind, number, flags, offset, width) in [
        (75, 4, 0_u16, 7_u8, 0_u16, 4_u16),
        (100, 4, 1_u16, 3_u8, 4_u16, 4_u16),
        (125, 5, 2_u16, 3_u8, 8_u16, 8_u16),
    ] {
        assert_eq!(before[base + at], kind);
        assert_eq!(&before[base + at + 5..base + at + 7], &number.to_le_bytes());
        assert_eq!(&before[base + at + 15..base + at + 17], &[flags, 0]);
        assert_eq!(
            &before[base + at + 21..base + at + 23],
            &offset.to_le_bytes()
        );
        assert_eq!(
            &before[base + at + 23..base + at + 25],
            &width.to_le_bytes()
        );
    }
    let pages = Pages {
        definition: definition as usize,
        data: definition as usize + 1,
        index: definition as usize + 2,
    };
    let id = placement::next_id(before, pages);
    let mut row = vec![3, 0];
    row.extend(id.to_le_bytes());
    row.extend(score.unwrap_or(0).to_le_bytes());
    row.extend(amount.unwrap_or(0).to_le_bytes());
    row.push(1 | if score.is_some() { 2 } else { 0 } | if amount.is_some() { 4 } else { 0 });
    placement::append(before, pages, id, &row)
}

/// Literal TCAC15 request for these retained high-water-two source fixtures.
/// The caller independently computes the full source digest; no codec is called.
pub fn binary_original(
    before_length: u64,
    before_binding: [u8; 32],
    table: &str,
    definition: u32,
    max_bytes: u16,
    source_class: u8,
) -> Vec<u8> {
    assert!((1..=255).contains(&max_bytes));
    assert!(matches!(source_class, 1 | 2));
    let column = "Payload";
    let mut wire = vec![0; 88];
    wire[..8].copy_from_slice(b"TCAC0015");
    wire[8..12].copy_from_slice(&((88 + table.len() + column.len()) as u32).to_le_bytes());
    wire[12..14].copy_from_slice(&15_u16.to_le_bytes());
    wire[16..24].copy_from_slice(&before_length.to_le_bytes());
    wire[24..56].copy_from_slice(&before_binding);
    wire[56..60].copy_from_slice(&(definition as i32).to_le_bytes());
    wire[60..64].copy_from_slice(&definition.to_le_bytes());
    wire[64..66].copy_from_slice(&2_u16.to_le_bytes());
    wire[66..68].copy_from_slice(&2_u16.to_le_bytes());
    wire[68..70].copy_from_slice(&(if source_class == 1 { 2_u16 } else { 3_u16 }).to_le_bytes());
    wire[70] = 9;
    wire[72..74].copy_from_slice(&(table.len() as u16).to_le_bytes());
    wire[74..76].copy_from_slice(&(column.len() as u16).to_le_bytes());
    wire[76] = source_class;
    wire[78..80].copy_from_slice(&max_bytes.to_le_bytes());
    wire.extend_from_slice(table.as_bytes());
    wire.extend_from_slice(column.as_bytes());
    wire
}
