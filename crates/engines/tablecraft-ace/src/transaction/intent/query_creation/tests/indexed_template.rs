//! Genuine-template Constant original and checked-V3 custody, with raw full images.
use super::{Error, Intent, budget, literal};
use crate::{
    InspectError, NativeImage, NativeQueryStorageChange, NativeRecoveryQualificationError,
    QueryCreationDefinition, QueryCreationError, RecoverableNativeQueryCreationPlan,
    read_saved_query_definition,
};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{Cursor, Seek, SeekFrom, Write},
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};
use tablecraft_io::journal::{self, JournalError, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::template as raw, support::io::journal::MemoryStorage,
};

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn source() -> raw::Source {
    let path = env::var_os("TABLECRAFT_QUERY_CREATION_TEMPLATE_SOURCE").unwrap();
    let before = fs::read(path).unwrap();
    // Provenance of private evidence, never an engine source-admission predicate.
    assert_eq!(
        <[u8; 32]>::from(Sha256::digest(&before)),
        [
            0xcd, 0xe2, 0x72, 0xfd, 0xb4, 0xb1, 0xcb, 0xf4, 0x67, 0xec, 0x58, 0x88, 0x3f, 0x68,
            0xb2, 0xf4, 0x5e, 0xf0, 0x00, 0x0c, 0xd4, 0x40, 0xe8, 0x5a, 0x09, 0x96, 0x1d, 0xd1,
            0x7e, 0xea, 0x5c, 0x81
        ]
    );
    let source = raw::created(before);
    assert_eq!(
        <[u8; 32]>::from(Sha256::digest(&source.expected)),
        [
            0x57, 0x11, 0x4f, 0xb9, 0xd1, 0x28, 0x7e, 0xe1, 0x2f, 0xf9, 0xc5, 0xe5, 0x0e, 0x63,
            0x38, 0xc3, 0xcb, 0x55, 0x6b, 0xbc, 0xdc, 0xd6, 0x81, 0xd1, 0x16, 0x1c, 0x47, 0x09,
            0xa5, 0xba, 0xbd, 0x13
        ]
    );
    source
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(61300),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn definition() -> QueryCreationDefinition {
    QueryCreationDefinition::capture("Created", "Answer", 99, date(), &mut budget(), &|| false)
        .unwrap()
}

fn plan(source: &raw::Source) -> RecoverableNativeQueryCreationPlan {
    image(&source.before)
        .plan_recoverable_query_creation(definition(), &mut budget(), &|| false)
        .unwrap()
}

fn wire(source: &raw::Source) -> Vec<u8> {
    literal(
        &source.before,
        ["Created", "Answer"],
        source.native_query_id,
        99,
        date(),
    )
}

fn original(source: &raw::Source) -> Intent {
    Intent::decode(&wire(source), &mut budget(), &|| false).unwrap()
}

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len(), "complete native image length");
    let first = actual
        .iter()
        .zip(expected)
        .position(|(left, right)| left != right);
    assert!(
        first.is_none(),
        "first differing complete-image byte: {first:?}"
    );
}

#[test]
#[ignore = "requires the pinned private retained ACE16 template path"]
fn indexed_template_tcqc1_actual_plan_matches_literal_original_and_independent_after() {
    let source = source();
    let captured = plan(&source);
    equal_image(captured.before_bytes(), &source.before);
    equal_image(captured.after_bytes(), &source.expected);
    assert_eq!(captured.native_query_id(), -2_147_483_639);
    assert_eq!(captured.native_query_id(), source.native_query_id);
    assert_eq!(
        captured.storage_change(),
        NativeQueryStorageChange::Existing
    );
    assert_eq!(captured.intent().name(), "Created");
    assert_eq!(captured.intent().alias(), "Answer");
    assert_eq!(captured.intent().value(), 99);
    assert_eq!(captured.intent().captured_at().to_bits(), date().to_bits());
    assert_eq!(
        captured.intent().before_length(),
        source.before.len() as u64
    );
    assert_eq!(
        captured.intent().encode(&mut budget(), &|| false).unwrap(),
        wire(&source)
    );
    let shared = captured.after_shared_bytes();
    assert_eq!(shared.as_ptr(), captured.after_bytes().as_ptr());
    let rebuilt = captured
        .requalify_with_budgets(image(&source.before), &mut budget(), &mut budget(), &|| {
            false
        })
        .unwrap();
    equal_image(rebuilt.after_bytes(), &source.expected);
    drop(rebuilt);
    equal_image(&shared, &source.expected);
    let fresh = image(&shared);
    let saved = read_saved_query_definition(
        &mut fresh.reader(),
        fresh.catalog().catalog().scope(),
        "Created",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(saved.origin().native_id(), source.native_query_id);
    assert_eq!(saved.rows().len(), 5);
    assert_eq!(saved.rows()[3].expression(), Some("99"));
    assert_eq!(saved.rows()[3].name1(), Some("Answer"));
}

#[derive(Clone, Copy)]
enum Publication {
    Pending,
    Mixed,
    Committed,
}

#[test]
#[ignore = "requires the pinned private retained ACE16 template path"]
fn indexed_template_tcqc1_pending_mixed_grown_eof_committed_and_settled_are_exact() {
    let source = source();
    assert_eq!(source.expected.len(), source.before.len() + 4096);
    for publication in [
        Publication::Pending,
        Publication::Mixed,
        Publication::Committed,
    ] {
        // NO_CLONE: Mutable protocol custody must be independent of the unchanged
        // full raw BEFORE/AFTER oracles used in every fresh reconstruction.
        let mut target = MemoryStorage::new(source.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        let prepared = plan(&source)
            .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
            .unwrap();
        match publication {
            Publication::Committed => prepared.commit(&mut budget(), &|| false).unwrap(),
            Publication::Pending => drop(prepared),
            Publication::Mixed => {
                drop(prepared);
                let differences: Vec<_> = source
                    .before
                    .iter()
                    .zip(&source.expected)
                    .enumerate()
                    .filter_map(|(offset, (old, new))| (old != new).then_some(offset))
                    .collect();
                assert!(differences.len() > 1);
                let split = differences[differences.len() / 2];
                // Publish only true AFTER bytes: the allocated DATA EOF first,
                // then a proper prefix of existing-page edits through real I/O.
                target
                    .seek(SeekFrom::Start(source.before.len() as u64))
                    .unwrap();
                target
                    .write_all(&source.expected[source.before.len()..])
                    .unwrap();
                target.seek(SeekFrom::Start(0)).unwrap();
                target.write_all(&source.expected[..split]).unwrap();
                assert_eq!(target.bytes.get_ref().len(), source.expected.len());
                assert_ne!(target.bytes.get_ref(), &source.before);
                assert_ne!(target.bytes.get_ref(), &source.expected);
            }
        }
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        let qualified = original(&source)
            .qualify_retained_recovery(checked, CatalogScope::new(61301), &mut budget(), &|| false)
            .unwrap();
        assert_eq!(target.writes, writes.0);
        let committed = matches!(publication, Publication::Committed);
        assert_eq!(
            qualified.state(),
            if committed {
                ResizableState::Committed
            } else {
                ResizableState::Pending
            }
        );
        let outcome = qualified
            .recover_retained(&mut target, &mut budget(), &|| false)
            .unwrap();
        assert_eq!(
            outcome,
            if committed {
                RecoveryOutcome::Committed
            } else {
                RecoveryOutcome::RolledBack
            }
        );
        let expected = if committed {
            &source.expected
        } else {
            &source.before
        };
        equal_image(target.bytes.get_ref(), expected);
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        original(&source)
            .qualify_retained_recovery(checked, CatalogScope::new(61302), &mut budget(), &|| false)
            .unwrap()
            .confirm_completed(&mut target, &mut budget(), &|| false)
            .unwrap();
        assert_eq!((target.writes, file.writes), writes);
        equal_image(target.bytes.get_ref(), expected);
    }
}

#[test]
#[ignore = "requires the pinned private retained ACE16 template path"]
fn indexed_template_tcqc1_stale_budget_cancel_and_foreign_after_keep_write_owners() {
    let source = source();
    // NO_CLONE: The stale protected-byte target is independently mutable while
    // the full genuine source remains the semantic-original binding oracle.
    let mut stale = source.before.clone();
    let last = stale.len() - 1;
    stale[last] ^= 1;
    assert!(matches!(
        plan(&source)
            .requalify_with_budgets(image(&stale), &mut budget(), &mut budget(), &|| false),
        Err(Error::BeforeMismatch)
    ));
    let mut target = MemoryStorage::new(stale);
    let mut file = MemoryStorage::new(Vec::new());
    assert!(matches!(
        plan(&source).prepare_retained(&mut target, &mut file, &mut budget(), &|| false),
        Err(JournalError::TargetMismatch)
    ));
    assert_eq!((target.writes, file.writes), (0, 0));
    assert!(file.bytes.get_ref().is_empty());
    equal_image(&target.bytes.get_ref()[..last], &source.before[..last]);
    assert_eq!(target.bytes.get_ref()[last], source.before[last] ^ 1);
    assert!(matches!(
        image(&source.before).plan_recoverable_query_creation(
            definition(), &mut ResourceBudget::new(0, 0, 0), &|| false,
        ),
        Err(Error::Native(QueryCreationError::Inspect(InspectError::Limit(error))))
            if error.resource == Resource::Steps
    ));
    for cancelled in [false, true] {
        // NO_CLONE: Each checked-journal failure owns its actual mutable target;
        // no earlier refusal or target state is reused as recovery authority.
        let mut target = MemoryStorage::new(source.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        drop(
            plan(&source)
                .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
                .unwrap(),
        );
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        let mut pool = if cancelled {
            budget()
        } else {
            ResourceBudget::new(0, 0, 0)
        };
        let result = original(&source).qualify_retained_recovery(
            checked,
            CatalogScope::new(61303),
            &mut pool,
            &|| cancelled,
        );
        if cancelled {
            assert!(matches!(
                result,
                Err(Error::Inspect(InspectError::Cancelled))
            ));
        } else {
            assert!(
                matches!(result, Err(Error::Inspect(InspectError::Limit(error))) if error.resource == Resource::Steps)
            );
        }
        assert_eq!((target.writes, file.writes), writes);
        equal_image(target.bytes.get_ref(), &source.before);
    }
    // NO_CLONE: The complete foreign AFTER is deliberately distinct from the
    // literal expected image, including its independently authored index bytes.
    let mut foreign = source.expected.clone();
    foreign[source.before.len() - 1] ^= 1;
    // NO_CLONE: Generic V3 pairing alone cannot confer native operation authority.
    let mut target = MemoryStorage::new(source.before.clone());
    let mut file = MemoryStorage::new(Vec::new());
    drop(
        journal::prepare_resizable_v3_expected(
            &mut target,
            &mut file,
            &source.before,
            &foreign,
            &mut budget(),
            &|| false,
        )
        .unwrap(),
    );
    let writes = (target.writes, file.writes);
    let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
    assert!(matches!(
        original(&source).qualify_retained_recovery(
            checked,
            CatalogScope::new(61304),
            &mut budget(),
            &|| false,
        ),
        Err(Error::Proof(
            NativeRecoveryQualificationError::ImageMismatch
        ))
    ));
    assert_eq!((target.writes, file.writes), writes);
    equal_image(target.bytes.get_ref(), &source.before);
}
