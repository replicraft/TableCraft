//! Public semantic-original gateway preserves the complete binding and feature boundary.
#[cfg(feature = "ace16-create")]
mod recovery;

use super::{
    NativeQueryRelationalReplacementIntent as Intent,
    QueryRelationalReplacementIntentError as Error,
};
use sha2::{Digest, Sha256};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    relational_select as relations,
    replacement::original::{self as raw, FrameProfile, OrdinaryKind, OrdinaryRequest},
};

#[cfg(not(feature = "ace16-create"))]
use tablecraft_io::journal;
#[cfg(not(feature = "ace16-create"))]
use tablecraft_model::CatalogScope;
#[cfg(not(feature = "ace16-create"))]
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::replacement::definition::{self, Body},
    support::io::journal::MemoryStorage,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn binding(before: &[u8]) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((before.len() as u64).to_le_bytes());
    digest.update(before);
    digest.finalize().into()
}

fn fixture() -> relations::Source {
    let mut source = relations::source(relations::Case::DistinctTables);
    source.before = relations::original::expected(
        &source,
        "Target",
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    source
}

fn ordinary(source: &relations::Source, kind: OrdinaryKind) -> Vec<u8> {
    raw::envelope(
        kind.tag(),
        raw::ordinary(OrdinaryRequest {
            before_length: source.before.len() as u64,
            before_binding: binding(&source.before),
            query_id: source.native_query_id,
            kind,
            expression: "88",
            captured_at: date(),
            profile: FrameProfile::RelationalPayload,
        }),
    )
}

#[test]
fn public_original_retains_exact_binding_and_refuses_any_changed_before() {
    let source = fixture();
    let bytes = raw::relational(&source, date(), binding(&source.before));
    let intent = Intent::decode(&bytes, &mut budget(), &|| false).unwrap();
    assert_eq!(intent.name(), "Target");
    assert_eq!(intent.native_query_id(), source.native_query_id);
    assert_eq!(intent.captured_update(), date());
    assert_eq!(intent.before_length(), source.before.len() as u64);
    intent
        .verify_before(&source.before, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(intent.encode(&mut budget(), &|| false).unwrap(), bytes);
    let mut changed = source.before;
    *changed.last_mut().unwrap() ^= 1;
    assert!(matches!(
        intent.verify_before(&changed, &mut budget(), &|| false),
        Err(Error::BeforeMismatch)
    ));
}

#[cfg(not(feature = "ace16-create"))]
#[test]
fn journal_only_valid_original_cannot_change_the_target_or_checked_journal() {
    let source = fixture();
    let wire = ordinary(&source, OrdinaryKind::Constant);
    let expected = definition::after(
        &source.before,
        source.native_query_id,
        Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: date(),
        },
        date(),
    );
    let mut target = MemoryStorage::new(source.before.clone());
    let mut file = MemoryStorage::new(Vec::new());
    drop(
        journal::prepare_resizable_v3_expected(
            &mut target,
            &mut file,
            &source.before,
            &expected,
            &mut budget(),
            &|| false,
        )
        .unwrap(),
    );
    let journal_bytes = file.bytes.get_ref().clone();
    let writes = (target.writes, file.writes);
    let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
    let error = match Intent::decode(&wire, &mut budget(), &|| false)
        .unwrap()
        .qualify_retained_recovery(checked, CatalogScope::new(62820), &mut budget(), &|| false)
    {
        Err(error) => error,
        Ok(_) => panic!("data decoding cannot supply native reconstruction"),
    };
    assert!(matches!(error, Error::UnsupportedSource));
    assert_eq!((target.writes, file.writes), writes);
    assert_eq!(target.bytes.get_ref(), &source.before);
    assert_eq!(file.bytes.get_ref(), &journal_bytes);
}
