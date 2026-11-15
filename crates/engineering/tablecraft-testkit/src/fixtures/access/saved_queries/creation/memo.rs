//! Independent canonical query Memo descriptors, page packing and usage maps.
use super::super::{Fragment, fragment_records_with};
use super::QueryStorage;
use crate::fixtures::access::{canonical_native17_creation, packed_record::append_record, put32};
use std::ops::Range;

const PAGE: usize = 4096;

pub(super) fn records(
    bytes: &mut Vec<u8>,
    definition: usize,
    fragments: &[Fragment<'_>],
) -> Vec<(u16, Vec<u8>)> {
    fragment_records_with(fragments, |text| encode(bytes, definition, text))
}

fn encode(bytes: &mut Vec<u8>, definition: usize, text: &str) -> Vec<u8> {
    let payload = text
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    if payload.len() <= 64 {
        let mut descriptor = (0x8000_0000 | payload.len() as u32).to_le_bytes().to_vec();
        descriptor.extend([0; 8]);
        descriptor.extend(payload);
        return descriptor;
    }
    let (owned, candidate) = expression_maps(bytes, definition);
    let single = payload.len() <= 4076;
    let chunk = if single { 4076 } else { 4072 };
    let mut references = Vec::new();
    for part in payload.chunks(chunk) {
        let length = part.len() + if single { 0 } else { 4 };
        let reference = allocate(bytes, owned, candidate, length);
        references.push(reference);
        let mut row = Vec::new();
        if !single {
            row.extend([0; 4]);
        }
        row.extend_from_slice(part);
        append_record(
            &mut bytes[(reference as usize >> 8) * PAGE..((reference as usize >> 8) + 1) * PAGE],
            &row,
        );
    }
    if !single {
        for (index, reference) in references.iter().copied().enumerate() {
            let page = reference as usize >> 8;
            let slot = reference as usize & 255;
            let row = page * PAGE + word(bytes, page * PAGE + 14 + 2 * slot);
            put32(bytes, row, references.get(index + 1).copied().unwrap_or(0));
        }
    }
    let tag = payload.len() as u32 | if single { 0x4000_0000 } else { 0 };
    let mut descriptor = tag.to_le_bytes().to_vec();
    descriptor.extend_from_slice(&references[0].to_le_bytes());
    descriptor.extend([0; 4]);
    descriptor
}

fn allocate(bytes: &mut Vec<u8>, owned: u32, candidate: u32, length: usize) -> u32 {
    let members = map_members(bytes, candidate);
    for page in members.into_iter().rev() {
        assert_eq!(&bytes[page * PAGE + 4..page * PAGE + 8], b"LVAL");
        let count = word(bytes, page * PAGE + 12);
        let free = word(bytes, page * PAGE + 2);
        if count < 255 && free >= length + 2 {
            return (page as u32) << 8 | count as u32;
        }
        set_member(bytes, candidate, page, false);
    }
    let page = bytes.len() / PAGE;
    assert!(
        page < 64,
        "this independent canonical map cohort covers 64 pages"
    );
    let global = PAGE + word(bytes, PAGE + 14);
    assert_eq!(&bytes[global..global + 5], &[0; 5]);
    assert!(page < (2 * PAGE - global - 5) * 8);
    let at = global + 5 + page / 8;
    assert_eq!(bytes[at] & (1 << (page % 8)), 0);
    let empty = canonical_native17_creation::packed(u32::from_le_bytes(*b"LVAL"), Vec::new());
    bytes.extend(empty);
    set_member(bytes, owned, page, true);
    set_member(bytes, candidate, page, true);
    (page as u32) << 8
}

fn expression_maps(bytes: &[u8], definition: usize) -> (u32, u32) {
    let base = definition * PAGE;
    let length = long(bytes, base + 8) as usize;
    assert_eq!(word(bytes, base + length - 12), 5);
    assert_eq!(word(bytes, base + length - 2), 0xffff);
    (
        long(bytes, base + length - 10),
        long(bytes, base + length - 6),
    )
}

fn map_members(bytes: &[u8], reference: u32) -> Vec<usize> {
    let page = reference as usize >> 8;
    let slot = reference as usize & 255;
    let start = word(bytes, page * PAGE + 14 + 2 * slot);
    let end = if slot == 0 {
        PAGE
    } else {
        word(bytes, page * PAGE + 12 + 2 * slot)
    };
    let row = &bytes[page * PAGE + start..page * PAGE + end];
    assert_eq!(&row[..5], &[0; 5]);
    row[5..]
        .iter()
        .enumerate()
        .flat_map(|(group, byte)| {
            (0..8).filter_map(move |bit| (byte & (1 << bit) != 0).then_some(group * 8 + bit))
        })
        .collect()
}

fn set_member(bytes: &mut [u8], reference: u32, member: usize, present: bool) {
    let page = reference as usize >> 8;
    let slot = reference as usize & 255;
    let row = page * PAGE + word(bytes, page * PAGE + 14 + 2 * slot);
    assert_eq!(&bytes[row..row + 5], &[0; 5]);
    let at = row + 5 + member / 8;
    if present {
        bytes[at] |= 1 << (member % 8);
    } else {
        bytes[at] &= !(1 << (member % 8));
    }
}

/// Locate real storage in this raw canonical cohort even after LVAL EOF growth.
pub(super) fn query_storage(bytes: &[u8]) -> QueryStorage {
    let base = 4 * PAGE;
    let count = word(bytes, base + 12);
    let mut end = PAGE;
    let mut definition = None;
    let name = b"M\0S\0y\0s\0Q\0u\0e\0r\0i\0e\0s\0";
    for slot in 0..count {
        let start = word(bytes, base + 14 + 2 * slot);
        let row = &bytes[base + start..base + end];
        end = start;
        let name_start = word(row, row.len() - 7);
        let name_end = word(row, row.len() - 9);
        if &row[name_start..name_end] == name.as_slice() {
            assert_eq!(word(row, 10), 1);
            assert!(definition.replace(long(row, 2) as usize).is_none());
        }
    }
    let definition = definition.unwrap();
    let data = map_members(bytes, long(bytes, definition * PAGE + 55));
    assert_eq!(data.len(), 1);
    QueryStorage {
        definition,
        data: data[0],
    }
}

fn word(bytes: &[u8], at: usize) -> usize {
    usize::from(u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap()))
}

fn long(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

/// Literal descriptor location and row references for one authored Expression.
pub struct Expression {
    pub descriptor: Range<usize>,
    pub references: Vec<u32>,
    pub payload: Vec<u8>,
}

/// Observe the raw Column Memo framing without a native decoder or SQL parser.
pub fn expressions(bytes: &[u8], native_id: i32) -> Vec<Expression> {
    let storage = query_storage(bytes);
    let base = storage.data * PAGE;
    let mut end = PAGE;
    let mut expressions = Vec::new();
    for slot in 0..word(bytes, base + 12) {
        let start = word(bytes, base + 14 + 2 * slot);
        let row = &bytes[base + start..base + end];
        end = start;
        if long(row, 2) as i32 != native_id || row[6] != 6 {
            continue;
        }
        let begin = word(row, row.len() - 11);
        let finish = word(row, row.len() - 13);
        let descriptor = base + start + begin..base + start + finish;
        let tag = long(bytes, descriptor.start);
        let length = (tag & 0x3fff_ffff) as usize;
        let mut references = Vec::new();
        let mut payload = Vec::new();
        if tag & 0x8000_0000 != 0 {
            assert_eq!(finish - begin, 12 + length);
            payload.extend_from_slice(&bytes[descriptor.start + 12..descriptor.end]);
        } else {
            assert_eq!(finish - begin, 12);
            let mut reference = long(bytes, descriptor.start + 4);
            while reference != 0 {
                assert!(!references.contains(&reference));
                references.push(reference);
                let page = reference as usize >> 8;
                let slot = reference as usize & 255;
                let base = page * PAGE;
                assert_eq!(&bytes[base + 4..base + 8], b"LVAL");
                let start = word(bytes, base + 14 + 2 * slot);
                let end = if slot == 0 {
                    PAGE
                } else {
                    word(bytes, base + 12 + 2 * slot)
                };
                if tag & 0x4000_0000 != 0 {
                    payload.extend_from_slice(&bytes[base + start..base + end]);
                    reference = 0;
                } else {
                    payload.extend_from_slice(&bytes[base + start + 4..base + end]);
                    reference = long(bytes, base + start);
                }
            }
        }
        assert_eq!(payload.len(), length);
        expressions.push(Expression {
            descriptor,
            references,
            payload,
        });
    }
    expressions
}

/// Literal Expression ownership and candidate membership after raw authoring.
pub fn members(bytes: &[u8]) -> (Vec<usize>, Vec<usize>) {
    let storage = query_storage(bytes);
    let (owned, candidate) = expression_maps(bytes, storage.definition);
    (map_members(bytes, owned), map_members(bytes, candidate))
}
