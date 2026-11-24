//! Independent raw overrides for readable selected-query metadata controls.
use super::super::memo;
use crate::fixtures::access::{canonical_native17_creation, packed_record::append_record};
use std::borrow::Cow;

/// Each outer `None` preserves the original cell; an inner `None` stores NULL.
/// These literal overrides deliberately permit unknown role metadata.
#[derive(Clone, Copy, Default)]
pub struct Cells<'a> {
    /// Stored fixed Flag cell, including its independent presence bit.
    pub flag: Option<Option<i16>>,
    /// Stored fixed LvExtra cell, including its independent presence bit.
    pub extra: Option<Option<i32>>,
    /// Stored short-text Name1 cell.
    pub name1: Option<Option<&'a str>>,
    /// Stored short-text Name2 cell.
    pub name2: Option<Option<&'a str>>,
    /// Stored inline Memo Expression cell; its text remains inert.
    pub expression: Option<Option<&'a str>>,
}

/// Override one literal native attribute in a selected object, repacking only
/// its existing query DATA page. The fixture must have one matching row and fit
/// that page. No native reader, writer, parser or production layout is used.
pub fn override_role(bytes: &mut [u8], native_id: i32, attribute: u8, cells: Cells<'_>) {
    let storage = memo::query_storage(bytes);
    let page_start = storage.data * 4096;
    let page = &bytes[page_start..page_start + 4096];
    let count = usize::from(u16::from_le_bytes(page[12..14].try_into().unwrap()));
    let mut rows = Vec::with_capacity(count);
    let mut end = 4096;
    let mut found = false;

    for slot in 0..count {
        let directory = 14 + 2 * slot;
        let start = usize::from(u16::from_le_bytes(
            page[directory..directory + 2].try_into().unwrap(),
        ));
        let row = &page[start..end];
        end = start;
        let object = i32::from_le_bytes(row[2..6].try_into().unwrap());
        if object == native_id && row[6] == attribute {
            assert!(!found, "unique selected raw role");
            found = true;
            rows.push(Cow::Owned(overridden(row, cells)));
        } else {
            rows.push(Cow::Borrowed(row));
        }
    }

    assert!(found, "selected raw role exists");
    let mut packed = canonical_native17_creation::packed(storage.definition as u32, Vec::new());
    for row in rows {
        append_record(&mut packed, &row);
    }
    bytes[page_start..page_start + 4096].copy_from_slice(&packed);
}

fn overridden(row: &[u8], cells: Cells<'_>) -> Vec<u8> {
    // NO_CLONE: Only the changed row needs independently mutable fixed bytes;
    // unrelated rows remain borrowed until the raw DATA page is repacked.
    let mut fixed = row[..13].to_vec();
    let mut presence = *row.last().unwrap();
    if let Some(flag) = cells.flag {
        fixed[7..9].copy_from_slice(&flag.unwrap_or(0).to_le_bytes());
        set_presence(&mut presence, 0x40, flag.is_some());
    }
    if let Some(extra) = cells.extra {
        fixed[9..13].copy_from_slice(&extra.unwrap_or(0).to_le_bytes());
        set_presence(&mut presence, 0x80, extra.is_some());
    }

    let mut offsets = vec![13_u16];
    for (index, replacement) in [None, cells.name1, cells.name2, cells.expression]
        .into_iter()
        .enumerate()
    {
        if let Some(replacement) = replacement {
            set_presence(&mut presence, 1 << (index + 2), replacement.is_some());
            if let Some(text) = replacement {
                let payload: Vec<_> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
                if index == 3 {
                    fixed.extend(
                        (0x8000_0000 | u32::try_from(payload.len()).unwrap()).to_le_bytes(),
                    );
                    fixed.extend([0; 8]);
                }
                fixed.extend(payload);
            }
        } else {
            let start = variable_offset(row, index);
            let end = variable_offset(row, index + 1);
            fixed.extend_from_slice(&row[start..end]);
        }
        offsets.push(u16::try_from(fixed.len()).unwrap());
    }

    for offset in offsets.into_iter().rev() {
        fixed.extend(offset.to_le_bytes());
    }
    fixed.extend(4_u16.to_le_bytes());
    fixed.push(presence);
    fixed
}

fn variable_offset(row: &[u8], index: usize) -> usize {
    let position = row.len() - 3 - 2 * (index + 1);
    usize::from(u16::from_le_bytes(
        row[position..position + 2].try_into().unwrap(),
    ))
}

fn set_presence(presence: &mut u8, mask: u8, present: bool) {
    if present {
        *presence |= mask;
    } else {
        *presence &= !mask;
    }
}
