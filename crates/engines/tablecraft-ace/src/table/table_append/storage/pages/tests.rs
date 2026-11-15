//! Literal native directory markers; no constructive page or record codec.
use super::{framing, ordinary};
use crate::{
    EditError, InspectError, WriteBlocker,
    format::reader::{Reader, row_range},
    header::Header,
};
use std::io::Cursor;
use tablecraft_core::limits::ResourceBudget;

fn budget() -> ResourceBudget {
    ResourceBudget::new(1024 * 1024, 1000, 1_000_000)
}

fn page(owner: u32, words: &[u16]) -> [u8; 4096] {
    let mut page = [0; 4096];
    page[..2].copy_from_slice(&[1, 1]);
    page[4..8].copy_from_slice(&owner.to_le_bytes());
    page[12..14].copy_from_slice(&(words.len() as u16).to_le_bytes());
    for (slot, word) in words.iter().enumerate() {
        page[14 + 2 * slot..16 + 2 * slot].copy_from_slice(&word.to_le_bytes());
    }
    let start = words.last().map_or(4096, |word| usize::from(word & 0x1fff));
    page[2..4].copy_from_slice(&((start - 14 - 2 * words.len()) as u16).to_le_bytes());
    page
}

fn with_reader<T>(page: &[u8; 4096], run: impl FnOnce(&mut Reader<'_, Cursor<&[u8]>>) -> T) -> T {
    let mut bytes = vec![0; 3 * 4096];
    bytes[..4].copy_from_slice(&[0, 1, 0, 0]);
    bytes[4..20].copy_from_slice(b"Standard ACE DB\0");
    bytes[20] = 2;
    bytes[62..66].copy_from_slice(&[0xfb, 0x8a, 0xbc, 0x4e]);
    bytes[2 * 4096..].copy_from_slice(page);
    let header = Header::parse(&bytes[..66], bytes.len() as u64).unwrap();
    let mut input = Cursor::new(bytes.as_slice());
    let mut work = budget();
    let mut reader = Reader {
        source: &mut input,
        header,
        budget: &mut work,
        cancelled: &|| false,
        reads: 0,
    };
    run(&mut reader)
}

#[test]
fn physical_census_retains_empty_deleted_relocated_slots_without_live_row_authority() {
    let mut raw = page(2, &[4092, 0xcffc, 0xcffc, 4088]);
    raw[4092..].copy_from_slice(&[1, 0, 7, 0]);
    raw[4088..4092].copy_from_slice(&[1, 0, 9, 0]);
    with_reader(&raw, |reader| {
        assert_eq!(framing(&raw, 2, reader).unwrap(), 4);
        assert_eq!(ordinary(2, 2, &[2], reader).unwrap(), 2);
    });
    // General explicit live/LVAL locations remain closed even though physical
    // preservation can retain these marker words without inventing a payload.
    assert!(matches!(row_range(&raw, 1), Err(InspectError::Malformed)));
    assert!(matches!(row_range(&raw, 2), Err(InspectError::Malformed)));
    let lval = page(u32::from_le_bytes(*b"LVAL"), &[0xd000, 0xd000]);
    with_reader(&lval, |reader| {
        assert_eq!(
            framing(&lval, u32::from_le_bytes(*b"LVAL"), reader).unwrap(),
            2
        );
    });
    assert!(matches!(row_range(&lval, 0), Err(InspectError::Malformed)));
}

#[test]
fn empty_live_incomplete_flags_unknown_bits_and_bad_geometry_remain_refusals() {
    for word in [0x1000, 0x5000, 0x9000, 0xdfff] {
        let raw = page(2, &[word]);
        with_reader(&raw, |reader| {
            assert!(matches!(
                framing(&raw, 2, reader),
                Err(EditError::Inspect(InspectError::Malformed))
            ));
        });
    }
    let unknown = page(2, &[0xf000]);
    with_reader(&unknown, |reader| {
        assert!(matches!(
            framing(&unknown, 2, reader),
            Err(EditError::Inspect(InspectError::Unsupported))
        ));
    });
    let mut below_directory = page(2, &[0xd000]);
    below_directory[14..16].copy_from_slice(&0xc00f_u16.to_le_bytes());
    with_reader(&below_directory, |reader| {
        assert!(matches!(
            framing(&below_directory, 2, reader),
            Err(EditError::Inspect(InspectError::Malformed))
        ));
    });
    let inverted = page(2, &[4092, 0xcffe]);
    with_reader(&inverted, |reader| {
        assert!(matches!(
            framing(&inverted, 2, reader),
            Err(EditError::Inspect(InspectError::Malformed))
        ));
    });
    let mut wrong_free = page(2, &[0xd000]);
    wrong_free[2..4].copy_from_slice(&0_u16.to_le_bytes());
    with_reader(&wrong_free, |reader| {
        assert!(matches!(
            framing(&wrong_free, 2, reader),
            Err(EditError::Unsupported(WriteBlocker::ActiveContent))
        ));
    });
}

#[test]
fn deleted_root_payloads_are_opaque_but_live_reachable_overflow_is_checked() {
    // Literal native directory/body bytes, independent of the record encoder.
    // The first retired body resembles an out-of-file pointer; the second is
    // too short for any pointer or record header. Neither is a logical row.
    let mut retired = page(2, &[0xcffc, 0xcffb]);
    retired[4092..].copy_from_slice(&[0xff; 4]);
    retired[4091] = 0xa5;
    with_reader(&retired, |reader| {
        assert_eq!(ordinary(2, 2, &[2], reader).unwrap(), 0);
    });

    // A live overflow root resolves to a deleted-marked physical record. Its
    // root remains live and the complete chain must still be read and owned.
    let mut live = page(2, &[0x4ffc, 0x8ff8]);
    live[4092..].copy_from_slice(&[1, 2, 0, 0]);
    live[4088..4092].copy_from_slice(&[1, 0, 9, 0]);
    with_reader(&live, |reader| {
        assert_eq!(ordinary(2, 2, &[2], reader).unwrap(), 1);
    });
    with_reader(&live, |reader| {
        assert!(matches!(
            ordinary(2, 2, &[], reader),
            Err(EditError::Inspect(InspectError::Unsupported))
        ));
    });

    // The same retired pointer bytes are followed when a genuine live root
    // reaches that slot. Deleted flags at depth>0 cannot hide a foreign tail.
    let mut reachable = page(2, &[0x4ffc, 0xcff8]);
    reachable[4092..].copy_from_slice(&[1, 2, 0, 0]);
    reachable[4088..4092].copy_from_slice(&[0xff; 4]);
    with_reader(&reachable, |reader| {
        assert!(matches!(
            ordinary(2, 2, &[2], reader),
            Err(EditError::Inspect(InspectError::Malformed))
        ));
    });
    for target in [
        [0, 2, 0, 0], // Live self-cycle.
        [7, 2, 0, 0], // Missing slot on an owned page.
        [0, 3, 0, 0], // Outside actual file geometry.
    ] {
        live[4092..].copy_from_slice(&target);
        with_reader(&live, |reader| {
            assert!(matches!(
                ordinary(2, 2, &[2], reader),
                Err(EditError::Inspect(InspectError::Malformed))
            ));
        });
    }
}
