//! Literal counted frames qualify data decoding independently of construction.
use super::{
    NativeRelationalSelectQueryCreationIntent as Intent,
    RelationalSelectQueryCreationIntentError as Error,
};
use crate::{
    InspectError, NativeDeleteQueryCreationIntent, NativeLocalSelectQueryCreationIntent,
    NativeQueryBodyReplacementIntent, NativeQueryCreationIntent, NativeSelectQueryCreationIntent,
    NativeUpdateQueryCreationIntent,
};
use sha2::{Digest, Sha256};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};
use tablecraft_testkit::fixtures::access::saved_queries::creation::relational_select::{
    self as raw, original,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(128 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn literal(source: &raw::Source) -> Vec<u8> {
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((source.before.len() as u64).to_le_bytes());
    digest.update(&source.before);
    original::frame(source, "Joined", date(), digest.finalize().into())
}

#[test]
fn literal_distinct_and_repeated_sources_roundtrip_exact_bytes_and_bind_complete_before() {
    for case in [raw::Case::DistinctTables, raw::Case::SelfJoin] {
        let source = raw::source(case);
        let bytes = literal(&source);
        let decoded = Intent::decode(&bytes, &mut budget(), &|| false).unwrap();
        assert_eq!(decoded.name(), "Joined");
        assert_eq!(decoded.native_query_id(), source.native_query_id);
        assert_eq!(decoded.before_length(), source.before.len() as u64);
        assert_eq!(decoded.captured_at(), date());
        assert_eq!(decoded.declaration().sources().len(), 2);
        assert_eq!(decoded.declaration().roots(), &[2]);
        assert_eq!(decoded.source_occurrences().len(), 2);
        for (actual, expected) in decoded.source_occurrences().iter().zip(source.identities) {
            assert_eq!((actual.native_id(), actual.definition_page()), expected);
        }
        let bindings: Vec<_> = decoded
            .projected_native_bindings()
            .iter()
            .map(|binding| binding.map(|value| (value.occurrence(), value.native_number())))
            .collect();
        assert_eq!(bindings, [Some((0, 0)), Some((1, 1))]);
        decoded
            .verify_before(&source.before, &mut budget(), &|| false)
            .unwrap();
        assert_eq!(decoded.encode(&mut budget(), &|| false).unwrap(), bytes);

        let mut changed = source.before;
        let last = changed.len() - 1;
        changed[last] ^= 1;
        assert!(matches!(
            decoded.verify_before(&changed, &mut budget(), &|| false),
            Err(Error::BeforeMismatch)
        ));
    }
}

#[test]
fn malformed_late_payload_and_relational_roles_refuse_before_any_owned_allocation() {
    let source = raw::source(raw::Case::DistinctTables);
    let bytes = literal(&source);
    for end in 0..bytes.len() {
        assert!(
            Intent::decode(&bytes[..end], &mut budget(), &|| false).is_err(),
            "truncation {end}"
        );
    }
    // These offsets describe the independently authored literal above, never
    // production layout constants or values read from the encoder.
    let sources = 116 + "Joined".len();
    let second = sources + 16 + "Items".len() + 1;
    let nodes = second + 16 + "Changes".len() + 1;
    let join = nodes + 2 * 28;
    let roots = join + 28 + "([l].[Id] = [r].[Id])".len();
    let projection = roots + 4;
    let mut faults = Vec::new();
    for (at, replacement) in [
        (14, 1),                         // Reserved presence bit.
        (70, 1),                         // Reserved header cell.
        (114, 1),                        // Reserved tail.
        (sources + 14, 1),               // Reserved source cell.
        (second + 16 + 7, b'l'),         // Ambiguous effective labels.
        (nodes + 4, 2),                  // Missing/ranged source leaf.
        (nodes + 28 + 4, 0),             // Repeated occurrence leaf.
        (join + 1, 4),                   // Unknown native join kind.
        (join + 8, 2),                   // Child is its own parent.
        (join + 12, 0),                  // Shared child.
        (join + 16, 1),                  // Left endpoint outside left component.
        (roots, 0),                      // Roots omit the actual joined component.
        (projection, 0),                 // Direct field lacks binding presence.
        (projection + 2, 1),             // Reserved binding cell.
        (projection + 4, 2),             // Source occurrence outside declaration.
        (projection + 8 + 16 + 2, b'r'), // Field qualifier disagrees with binding.
        (bytes.len() - 1, 0xff),         // Invalid UTF-8 at the final role payload.
    ] {
        let mut altered = bytes.clone();
        altered[at] = replacement;
        faults.push(altered);
    }
    let mut impossible_count = bytes.clone();
    impossible_count[80..84].copy_from_slice(&u32::MAX.to_le_bytes());
    faults.push(impossible_count);
    let mut trailing = bytes.clone();
    trailing.push(0);
    let total = trailing.len() as u32;
    trailing[8..12].copy_from_slice(&total.to_le_bytes());
    faults.push(trailing);

    for altered in faults {
        assert!(matches!(
            Intent::decode(
                &altered,
                &mut ResourceBudget::new(0, 2_000_000, 500_000_000),
                &|| false
            ),
            Err(Error::InvalidRecord)
        ));
    }
    assert!(matches!(
        Intent::decode(&bytes, &mut ResourceBudget::new(0, 2_000_000, 500_000_000), &|| false),
        Err(Error::Inspect(InspectError::Limit(error))) if error.resource == Resource::Bytes
    ));
    assert!(matches!(
        Intent::decode(&bytes, &mut budget(), &|| true),
        Err(Error::Inspect(InspectError::Cancelled))
    ));
}

#[test]
fn nominal_relational_frame_does_not_expand_any_existing_original_decoder() {
    let source = raw::source(raw::Case::SelfJoin);
    let bytes = literal(&source);
    assert!(NativeQueryCreationIntent::decode(&bytes, &mut budget(), &|| false).is_err());
    assert!(
        NativeLocalSelectQueryCreationIntent::decode(&bytes, &mut budget(), &|| false).is_err()
    );
    assert!(NativeSelectQueryCreationIntent::decode(&bytes, &mut budget(), &|| false).is_err());
    assert!(NativeUpdateQueryCreationIntent::decode(&bytes, &mut budget(), &|| false).is_err());
    assert!(NativeDeleteQueryCreationIntent::decode(&bytes, &mut budget(), &|| false).is_err());
    assert!(NativeQueryBodyReplacementIntent::decode(&bytes, &mut budget(), &|| false).is_err());

    let mut next_version = bytes;
    next_version[7] = b'7';
    assert!(matches!(
        Intent::decode(&next_version, &mut budget(), &|| false),
        Err(Error::UnsupportedVersion)
    ));
}
