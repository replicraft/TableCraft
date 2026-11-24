//! Independent fixed TCQC6 frame, with literal geometry and no production codec.
use super::{Join, Request, Source, Table, after};
use crate::fixtures::access::saved_queries::creation::select::Projection;
use crate::fixtures::access::{put16, put32};
use tablecraft_core::values::LegacyDateTime;

/// Frame an INNER join with two qualified fields and two actual source facts.
///
/// The caller supplies its independently computed full-BEFORE binding; this raw
/// owner has no engine, transaction, hashing or filesystem dependency.
pub fn frame(
    source: &Source,
    destination: &str,
    captured_at: LegacyDateTime,
    before_binding: [u8; 32],
) -> Vec<u8> {
    let mut bytes = vec![0; 116];
    bytes[..8].copy_from_slice(b"TCQC0006");
    put16(&mut bytes, 12, 6);
    bytes[16..24].copy_from_slice(&(source.before.len() as u64).to_le_bytes());
    bytes[24..56].copy_from_slice(&before_binding);
    bytes[56..60].copy_from_slice(&source.native_query_id.to_le_bytes());
    bytes[60..68].copy_from_slice(&captured_at.to_bits().to_le_bytes());
    put32(&mut bytes, 76, 2);
    put32(&mut bytes, 80, 3);
    put32(&mut bytes, 84, 1);
    put32(&mut bytes, 92, 2);
    put16(&mut bytes, 112, u16::try_from(destination.len()).unwrap());
    bytes.extend_from_slice(destination.as_bytes());

    for ((name, (native_id, definition)), alias) in
        source.tables.iter().zip(source.identities).zip(["l", "r"])
    {
        bytes.extend_from_slice(&native_id.to_le_bytes());
        bytes.extend_from_slice(&definition.to_le_bytes());
        bytes.extend_from_slice(&u16::try_from(name.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(name.as_bytes());
        bytes.extend_from_slice(alias.as_bytes());
    }

    for occurrence in [0_u32, 1] {
        let mut leaf = [0; 28];
        leaf[4..8].copy_from_slice(&occurrence.to_le_bytes());
        bytes.extend_from_slice(&leaf);
    }
    let condition = "([l].[Id] = [r].[Id])";
    let mut join = [0; 28];
    join[0] = 1;
    join[1] = 1;
    join[12..16].copy_from_slice(&1_u32.to_le_bytes());
    join[20..24].copy_from_slice(&1_u32.to_le_bytes());
    join[24..28].copy_from_slice(&(condition.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&join);
    bytes.extend_from_slice(condition.as_bytes());
    bytes.extend_from_slice(&2_u32.to_le_bytes());

    for (occurrence, number, name, qualifier, alias) in [
        (0_u32, 0_u16, "Id", "l", "Key"),
        (1, 1, "Score", "r", "Amount"),
    ] {
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&occurrence.to_le_bytes());
        bytes.extend_from_slice(&number.to_le_bytes());
        bytes.push(0);
        bytes.push(3);
        bytes.extend_from_slice(&(name.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&(qualifier.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&(alias.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(name.as_bytes());
        bytes.extend_from_slice(qualifier.as_bytes());
        bytes.extend_from_slice(alias.as_bytes());
    }
    let length = u32::try_from(bytes.len()).unwrap();
    put32(&mut bytes, 8, length);
    bytes
}

/// Independently construct the complete native AFTER for the fixed frame above.
pub fn expected(source: &Source, destination: &str, captured_at: LegacyDateTime) -> Vec<u8> {
    let tables = [
        Table {
            name: source.tables[0],
            alias: Some("l"),
        },
        Table {
            name: source.tables[1],
            alias: Some("r"),
        },
    ];
    let joins = [Join {
        left: "l",
        right: "r",
        kind: 1,
        condition: "([l].[Id] = [r].[Id])",
    }];
    let projections = [
        Projection {
            expression: "[l].[Id]",
            alias: Some("Key"),
        },
        Projection {
            expression: "[r].[Score]",
            alias: Some("Amount"),
        },
    ];
    after(
        &source.before,
        source.native_query_id,
        Request {
            destination,
            tables: &tables,
            joins: &joins,
            flags: 0,
            top: None,
            parameters: &[],
            projections: &projections,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at,
        },
    )
}
