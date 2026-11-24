//! Independent opaque QueryDef catalog/fragment composition for preservation tests.
use crate::fixtures::access::saved_queries::{
    Fragment,
    creation::{QueryIdentity, append_query, memo},
};
use std::borrow::Cow;
use tablecraft_core::values::LegacyDateTime;

const ORDERS: [[u8; 4]; 8] = [
    [0, 0, 0, 1],
    [0, 0, 0, 2],
    [0, 0, 0, 3],
    [0, 0, 0, 4],
    [0, 0, 0, 5],
    [0, 0, 0, 6],
    [0, 0, 0, 7],
    [0, 0, 0, 8],
];

/// Append literal catalog flags and native fragment cells to an existing image.
/// The caller supplies independent family/type/role facts, including deliberately
/// malformed controls. No production query family, reader, writer or parser is used.
pub fn append(
    before: &[u8],
    native_query_id: i32,
    name: &str,
    catalog_flags: u32,
    fragments: &[Fragment<'_>],
) -> Vec<u8> {
    append_query(
        Cow::Borrowed(before),
        QueryIdentity {
            native_id: native_query_id,
            flags: catalog_flags,
        },
        name,
        LegacyDateTime::from_ole_days(-3.25).unwrap(),
        memo::query_storage(before),
        fragments,
    )
}

fn row(object: i32, attribute: u8, position: usize) -> Fragment<'static> {
    Fragment {
        object: Some(object),
        attribute: Some(attribute),
        order: Some(&ORDERS[position]),
        ..Default::default()
    }
}

/// Append six standard stored families and a joined DELETE as opaque bystanders.
/// IDs advance from `first_id` in the returned order: Crosstab, Append,
/// MakeTable, Ddl, PassThrough, Union and JoinedDelete. SQL/provider strings are
/// literal data; the independent Memo encoder chooses inline/single/chained
/// storage from `opaque_sql` length without opening, parsing or running it.
///
/// The family/type pairs and role placement follow Jackcess's public query
/// metadata mapping. These fixtures establish byte-preservation facts only,
/// never the executability or selected-write admission of these stored forms.
pub fn known_cohort(before: &[u8], first_id: i32, opaque_sql: &str) -> Vec<u8> {
    let mut bytes = Cow::Borrowed(before);
    for (offset, name, flags, kind) in [
        (0, "CrossBystander", 0x10, 6),
        (1, "AppendBystander", 0x40, 3),
        (2, "MakeBystander", 0x50, 2),
        (3, "DdlBystander", 0x60, 7),
        (4, "PassBystander", 0x70, 8),
        (5, "UnionBystander", 0x80, 9),
        (6, "JoinedDeleteBystander", 0x20, 5),
    ] {
        let id = first_id.checked_add(offset).unwrap();
        let mut fragments = vec![
            row(id, 0, 0),
            Fragment {
                flag: Some(kind),
                ..row(id, 1, 1)
            },
        ];
        match kind {
            6 => {
                fragments.extend([
                    Fragment {
                        flag: Some(0),
                        ..row(id, 3, 2)
                    },
                    Fragment {
                        name1: Some("Items"),
                        name2: Some("pivot_source"),
                        ..row(id, 5, 3)
                    },
                    Fragment {
                        expression: Some("Sum([Score])"),
                        flag: Some(0),
                        name1: Some("Total score"),
                        ..row(id, 6, 4)
                    },
                    Fragment {
                        expression: Some("[Id]"),
                        flag: Some(1),
                        ..row(id, 6, 5)
                    },
                    Fragment {
                        flag: Some(4),
                        name1: Some("Floor"),
                        ..row(id, 2, 6)
                    },
                ]);
            }
            3 | 2 => {
                fragments[1].name1 = Some("Opaque destination");
                fragments[1].name2 = Some("unopened-target.accdb");
                fragments[1].expression = Some("MS Access;");
                fragments.extend([
                    Fragment {
                        name1: Some("Items"),
                        ..row(id, 5, 2)
                    },
                    Fragment {
                        expression: Some("[Score]"),
                        flag: Some(0),
                        name2: (kind == 3).then_some("Destination score"),
                        ..row(id, 6, 3)
                    },
                ]);
            }
            7 => fragments[1].expression = Some(opaque_sql),
            8 => {
                fragments[1].name1 = Some("ODBC;DRIVER=NeverOpen;DATABASE=literal-only;");
                fragments[1].expression = Some(opaque_sql);
            }
            9 => {
                fragments.extend([
                    Fragment {
                        flag: Some(2),
                        ..row(id, 3, 2)
                    },
                    Fragment {
                        expression: Some(opaque_sql),
                        name2: Some("X7YZ_____1"),
                        ..row(id, 5, 3)
                    },
                    Fragment {
                        expression: Some("SELECT [Id] FROM [Items]"),
                        name2: Some("X7YZ_____2"),
                        ..row(id, 5, 4)
                    },
                ]);
            }
            5 => {
                fragments.extend([
                    Fragment {
                        name1: Some("Items"),
                        name2: Some("left_source"),
                        ..row(id, 5, 2)
                    },
                    Fragment {
                        name1: Some("Items"),
                        name2: Some("right_source"),
                        ..row(id, 5, 3)
                    },
                    Fragment {
                        expression: Some("[left_source].[Id] = [right_source].[Id]"),
                        flag: Some(1),
                        name1: Some("left_source"),
                        name2: Some("right_source"),
                        ..row(id, 7, 4)
                    },
                    Fragment {
                        expression: Some("[left_source].*"),
                        flag: Some(0),
                        ..row(id, 6, 5)
                    },
                ]);
            }
            _ => unreachable!(),
        }
        fragments.push(row(id, 255, 7));
        bytes = Cow::Owned(append(&bytes, id, name, flags, &fragments));
    }
    bytes.into_owned()
}

/// Locate one literal fragment in the independent canonical source for faults.
/// Native IDs/attributes remain exact; duplicate or absent rows panic in test setup.
pub fn row_range(bytes: &[u8], object: i32, attribute: u8) -> std::ops::Range<usize> {
    let storage = memo::query_storage(bytes);
    record_range(bytes, storage.data, object, Some(attribute))
}

/// Locate an original catalog row in this independent native17 grammar.
pub fn catalog_range(bytes: &[u8], object: i32) -> std::ops::Range<usize> {
    record_range(bytes, 4, object, None)
}

fn record_range(
    bytes: &[u8],
    page: usize,
    object: i32,
    attribute: Option<u8>,
) -> std::ops::Range<usize> {
    let base = page * 4096;
    let count = usize::from(u16::from_le_bytes(
        bytes[base + 12..base + 14].try_into().unwrap(),
    ));
    let mut end = base + 4096;
    let mut found = None;
    for slot in 0..count {
        let directory = base + 14 + 2 * slot;
        let start = base
            + usize::from(u16::from_le_bytes(
                bytes[directory..directory + 2].try_into().unwrap(),
            ));
        if i32::from_le_bytes(bytes[start + 2..start + 6].try_into().unwrap()) == object
            && attribute.is_none_or(|attribute| bytes[start + 6] == attribute)
        {
            assert!(
                found.replace(start..end).is_none(),
                "unique raw fixture row"
            );
        }
        end = start;
    }
    found.expect("raw fixture row exists")
}

/// Locate the literal Expression Memo descriptor for a known non-NULL raw row.
pub fn expression_descriptor(bytes: &[u8], object: i32, attribute: u8) -> std::ops::Range<usize> {
    let row = row_range(bytes, object, attribute);
    assert_ne!(bytes[row.end - 1] & 0x20, 0);
    let offset = row.end - 3 - 2 * 4;
    let start = row.start
        + usize::from(u16::from_le_bytes(
            bytes[offset..offset + 2].try_into().unwrap(),
        ));
    start..start + 12
}

/// Locate the raw Memo-owned usage-map row in this canonical source grammar.
pub fn expression_owned_map(bytes: &[u8]) -> std::ops::Range<usize> {
    let definition = memo::query_storage(bytes).definition * 4096;
    let length =
        u32::from_le_bytes(bytes[definition + 8..definition + 12].try_into().unwrap()) as usize;
    let at = definition + length - 10;
    let reference = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let page = (reference as usize >> 8) * 4096;
    let slot = reference as usize & 255;
    let directory = page + 14 + 2 * slot;
    let start = page
        + usize::from(u16::from_le_bytes(
            bytes[directory..directory + 2].try_into().unwrap(),
        ));
    let end = if slot == 0 {
        page + 4096
    } else {
        page + usize::from(u16::from_le_bytes(
            bytes[directory - 2..directory].try_into().unwrap(),
        ))
    };
    assert_eq!(&bytes[start..start + 5], &[0; 5]);
    start..end
}
