//! Independent raw allocation polarity, ownership and stale-payload controls.
use crate::{EditError, InspectError, NativeImage, table::table_append::Inventory};
use std::io::Cursor;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::{
    canonical_created_number::mixed::after_off::deleted_field::populated::{
        Case, readdition::Target,
    },
    canonical_table_drop::current::{self as raw, History},
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(128 * 1024 * 1024, 1_000_000, 128 * 1024 * 1024)
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(875),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn allocation_bit(bytes: &mut [u8], page: usize, free: bool) {
    // Independent raw fixture's represented inline global map, page1/slot0.
    let start = usize::from(u16::from_le_bytes(bytes[4110..4112].try_into().unwrap()) & 0x1fff);
    let row = 4096 + start;
    assert_eq!(bytes[row], 0);
    assert_eq!(&bytes[row + 1..row + 5], &[0; 4]);
    let offset = row + 5 + page / 8;
    assert!(offset < 8192);
    let mask = 1 << (page % 8);
    if free {
        bytes[offset] |= mask;
    } else {
        bytes[offset] &= !mask;
    }
}

#[test]
fn globally_free_opaque_and_former_definition_bytes_are_preserved_not_reused() {
    for former_definition in [false, true] {
        let source = raw::source(Case::NumberPresent, Target::Number, true, History::Inserted);
        let mut before = raw::after(&source);
        let number = before.len() / 4096;
        let mut stale = [0xa5; 4096];
        if former_definition {
            // Exact old native declaration bytes, now only globally free payload.
            stale.copy_from_slice(&before[7 * 4096..8 * 4096]);
            assert_eq!(&stale[..2], &[2, 1]);
        }
        before.extend_from_slice(&stale);
        allocation_bit(&mut before, number, true);
        let source = image(&before);
        let inventory = Inventory::capture(&source, &mut budget(), &|| false).unwrap();
        inventory.require_source(&source).unwrap();
        assert_eq!(&source.as_bytes()[number * 4096..], &stale);
        let allocation = inventory
            .physical()
            .plan_allocation((number + 2) as u32, &mut budget(), &|| false)
            .unwrap();
        // NO_CLONE: Apply mutates a separate destination while the sealed
        // allocation/source owners retain the complete immutable BEFORE binding.
        let mut after = before.clone();
        after.resize((number + 2) * 4096, 0);
        allocation
            .apply(&mut after, &mut budget(), &|| false)
            .unwrap();
        allocation
            .verify_after(&after, &mut budget(), &|| false)
            .unwrap();
        assert_eq!(&after[number * 4096..(number + 1) * 4096], &stale);
        let start = usize::from(u16::from_le_bytes(after[4110..4112].try_into().unwrap()) & 0x1fff);
        let bitmap = 4096 + start + 5;
        assert_ne!(after[bitmap + number / 8] & (1 << (number % 8)), 0);
        assert_eq!(
            after[bitmap + (number + 1) / 8] & (1 << ((number + 1) % 8)),
            0
        );
        for (offset, (&old, &new)) in before.iter().zip(&after).enumerate() {
            if old != new {
                assert!(
                    allocation
                        .allowed_before_ranges()
                        .iter()
                        .any(|range| range.contains(&offset))
                );
            }
        }
        // The identical unclaimed payload has no authority when allocated.
        allocation_bit(&mut before, number, false);
        let source = image(&before);
        assert!(Inventory::capture(&source, &mut budget(), &|| false).is_err());
    }
}

#[test]
fn actual_live_definition_owned_data_index_and_map_pages_cannot_be_globally_free() {
    for page in [7, 8, 9, 3] {
        let source = raw::source(Case::NumberPresent, Target::Number, true, History::Inserted);
        let mut before = source.bytes;
        let source = image(&before);
        Inventory::capture(&source, &mut budget(), &|| false).unwrap();
        allocation_bit(&mut before, page, true);
        let source = image(&before);
        assert!(matches!(
            Inventory::capture(&source, &mut budget(), &|| false),
            Err(EditError::Inspect(InspectError::Malformed))
        ));
    }
}
